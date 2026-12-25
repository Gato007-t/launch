//! The boot renderer becomes the title screen's: the menu's atlas, glint textures and panorama
//! replace its placeholders in place. A whole renderer was built for them, a second time through
//! every pipeline of the world while the player waited for the menu.
use super::*;

/// What the title screen draws with that the boot screen doesn't have.
pub struct TitleArtwork<'a> {
    /// The shared atlas: pixels, width and height.
    pub atlas: (&'a [u8], u32, u32),
    /// `enchanted_glint_item`: pixels, width and height.
    pub glint: (&'a [u8], u32, u32),
    pub panorama: Arc<panorama::Faces>,
}

impl Renderer {
    /// Draw the next frames with `artwork`. Only a renderer whose frames hold nothing but the
    /// title's panorama and the HUD can take it: the entities' bindings keep the old atlas.
    /// After an error the renderer is as it was.
    pub fn show_title(&mut self, artwork: TitleArtwork<'_>) -> Result<()> {
        if self.device_lost() {
            return Err("the graphics device was lost".into());
        }
        let (device, queue) = (&self.device, &self.queue);
        let (pixels, width, height) = artwork.atlas;
        let limit = device.limits().max_texture_dimension_2d;
        if width.max(height) > limit {
            return Err(format!(
                "the shared atlas is {width}x{height}; this GPU allows {limit}x{limit}"
            )
            .into());
        }
        let texture = |label, usage, (pixels, width, height): (&[u8], u32, u32)| {
            upload::create_texture_with_data(
                device,
                queue,
                &wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    usage,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                },
                pixels,
            )
        };
        let atlas = texture(
            "Shared atlas",
            shared_atlas_usage(&self.adapter, device),
            (pixels, width, height),
        );
        let glint =
            if texture_within_limit("Enchanted glint", artwork.glint.1, artwork.glint.2, limit) {
                artwork.glint
            } else {
                (FALLBACK_TEXEL, 1, 1)
            };
        let glint = texture(
            "Enchanted glint",
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            glint,
        )
        .create_view(&Default::default());
        self.hud.set_textures(
            device,
            &atlas.create_view(&Default::default()),
            &glint,
            &glint,
        );
        self.hud.atlas_texture = Some(atlas);
        self.panorama.set_faces(artwork.panorama);
        Ok(())
    }
}

/// What the shared atlas is used for.
pub(super) fn shared_atlas_usage(
    adapter: &wgpu::Adapter,
    device: &wgpu::Device,
) -> wgpu::TextureUsages {
    let mut usage = wgpu::TextureUsages::TEXTURE_BINDING
        | wgpu::TextureUsages::COPY_DST
        // COPY_SRC: a shader pack's weather copies the rain and snow sprites out.
        | wgpu::TextureUsages::COPY_SRC;
    if animate::SpriteAnimator::compute(adapter, device) {
        // STORAGE_BINDING: animated HUD/item/entity sprites update on the GPU (hud/animate.wgsl).
        usage |= wgpu::TextureUsages::STORAGE_BINDING;
    }
    usage
}

/// Vanilla's `GlintSampler`: repeated, linear, without mipmaps.
pub(crate) fn glint_sampler(device: &wgpu::Device) -> wgpu::Sampler {
    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("Glint"),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    })
}
