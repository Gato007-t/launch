//! `banco-subida [lado]`: sube una textura de lado × lado por bandas, como `gfx/upload.rs`, y cronometra cada parte.
use std::time::{Duration, Instant};

const ALIGN: usize = 256;

#[derive(Default)]
struct Parts {
    memory: Duration,
    copy: Duration,
    encode: Duration,
    submit: Duration,
    wait: Duration,
}

fn upload(device: &wgpu::Device, queue: &wgpu::Queue, side: u32, data: &[u8], band: usize, whole: bool) {
    let started = Instant::now();
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let created = started.elapsed();
    let mut p = Parts::default();
    let row = (side as usize * 4).next_multiple_of(ALIGN);
    let rows = (band / row).clamp(1, side as usize) as u32;
    let (mut previous, mut first) = (None, Duration::ZERO);
    let time = |into: &mut Duration, at: Instant| *into += at.elapsed();
    let mut n = 0;
    if whole {
        let at = Instant::now();
        queue.write_texture(
            texture.as_image_copy(),
            data,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row as u32), rows_per_image: Some(side) },
            texture.size(),
        );
        time(&mut p.copy, at);
        let at = Instant::now();
        previous = queue.submit([]);
        time(&mut p.submit, at);
    } else {
        for y in (0..side).step_by(rows as usize) {
            let (band_at, h) = (Instant::now(), rows.min(side - y));
            let bytes = &data[y as usize * row..(y + h) as usize * row];
            let at = Instant::now();
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: bytes.len() as u64,
                usage: wgpu::BufferUsages::MAP_WRITE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: true,
            });
            time(&mut p.memory, at);
            let at = Instant::now();
            buffer.slice(..).get_mapped_range_mut().expect("mapped").slice(..).copy_from_slice(bytes);
            buffer.unmap();
            time(&mut p.copy, at);
            let at = Instant::now();
            let mut encoder = device.create_command_encoder(&Default::default());
            encoder.copy_buffer_to_texture(
                wgpu::TexelCopyBufferInfo {
                    buffer: &buffer,
                    layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row as u32), rows_per_image: Some(h) },
                },
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d { x: 0, y, z: 0 },
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::Extent3d { width: side, height: h, depth_or_array_layers: 1 },
            );
            let commands = encoder.finish();
            time(&mut p.encode, at);
            let at = Instant::now();
            let index = queue.submit([commands]);
            time(&mut p.submit, at);
            let at = Instant::now();
            if let Some(earlier) = previous.replace(index.expect("submitted")) {
                let _ = device.poll(wgpu::PollType::Wait { submission_index: Some(earlier), timeout: None });
            }
            time(&mut p.wait, at);
            if n == 0 {
                first = band_at.elapsed();
            }
            n += 1;
        }
    }
    let at = Instant::now();
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    drop(previous);
    let ms = |d: Duration| d.as_secs_f64() * 1000.0;
    println!(
        "  {:>14}: {:7.1} ms | crear {:.1}, memoria {:.1}, copiar {:.1}, órdenes {:.1}, enviar {:.1}, esperar {:.1}, final {:.1} | {n} bandas, la primera {:.1}",
        if whole { "write_texture".to_owned() } else { format!("bandas {} MB", band >> 20) },
        ms(started.elapsed()), ms(created), ms(p.memory), ms(p.copy), ms(p.encode), ms(p.submit), ms(p.wait), ms(at.elapsed()), ms(first),
    );
}

fn main() {
    let side = std::env::args().nth(1).map_or(4096, |s| s.parse().expect("lado"));
    let data = vec![0x7F_u8; (side as usize * 4).next_multiple_of(ALIGN) * side as usize];
    for backends in [wgpu::Backends::DX12, wgpu::Backends::VULKAN] {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor { backends, ..wgpu::InstanceDescriptor::new_without_display_handle() });
        for adapter in pollster::block_on(instance.enumerate_adapters(backends)) {
            let info = adapter.get_info();
            println!("{} ({:?}, {:?})", info.name, info.backend, info.device_type);
            let Ok((device, queue)) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                required_limits: adapter.limits(),
                ..Default::default()
            })) else {
                println!("  sin dispositivo");
                continue;
            };
            for _ in 0..2 {
                upload(&device, &queue, side, &data, 2 << 20, false);
                upload(&device, &queue, side, &data, 16 << 20, false);
                upload(&device, &queue, side, &data, 0, true);
            }
        }
    }
}
