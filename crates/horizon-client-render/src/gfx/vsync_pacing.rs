//! VSync's pacing of a window's frames on Windows' Vulkan, with the GPU the slower side.
//!
//! On Windows in FIFO, wgpu waits on the CPU for the swapchain image before the frame is even
//! recorded (an acquire fence, for frame pacing over the driver's DXGI swapchain). The
//! presentation engine gives an image back on a vertical blank: with the GPU slower than the
//! display, the frame was recorded only from there, and the GPU waited for it with nothing to do
//! (190 FPS where the GPU draws 213: a 240 Hz display, a shader pack, 4.7 ms of GPU work a
//! frame). There the acquire leaves that wait to the frame's submission, once the frame is
//! recorded (`wgpu::hal::vulkan::set_acquire_wait_at_submit`), and the GPU always has the next
//! frame by the time it finishes one.
//!
//! With VSync on, a window also keeps at most one frame waiting on the GPU while the next is
//! made: the next frame reads its input once the GPU has taken the one before, not a frame
//! earlier, so a key reaches the screen sooner at the same frame rate. Only where the CPU waits
//! for each image before its frame is submitted (that fence): there a frame on the GPU never
//! waits for the display, so waiting for it is waiting for the GPU's work alone. Elsewhere
//! (Linux, without the fence) a frame can wait on the GPU for an image a compositor holds, for
//! as long as a hidden window stays hidden.
use std::collections::VecDeque;
use std::time::{Duration, Instant};

use super::Renderer;

/// The share of a refresh the GPU's frame takes from which the GPU is the slower side.
const GPU_BOUND: f32 = 0.85;
/// How often the display's refresh rate is read again (the window may move to another).
const REFRESH_CHECK: Duration = Duration::from_secs(2);
/// How far a new GPU time moves the smoothed one.
const SMOOTHING: f32 = 0.1;

#[derive(Default)]
pub(super) struct Pacing {
    /// The GPU's milliseconds a frame, smoothed; `None` without timestamps.
    gpu_ms: Option<f32>,
    /// The display's refresh period in milliseconds (`None`: unknown), and when it was read.
    refresh: Option<(Option<f32>, Instant)>,
    /// A window's VSync frames still on the GPU.
    in_flight: VecDeque<wgpu::SubmissionIndex>,
}

impl Pacing {
    /// Frames' GPU milliseconds as they come back (`GpuTimer::collect`).
    pub(super) fn note_gpu(&mut self, times: &[f32]) {
        for &ms in times {
            self.gpu_ms = Some(match self.gpu_ms {
                Some(smoothed) => smoothed + (ms - smoothed) * SMOOTHING,
                None => ms,
            });
        }
    }
    /// How long this frame's submission waited for its swapchain image: the display holding
    /// the frame back, not work.
    pub(super) fn take_image_wait(&self) -> Duration {
        wgpu::hal::vulkan::take_acquire_waited()
    }
    /// Whether the acquire leaves its wait for the image to the frame's submission: when the
    /// GPU takes most of a refresh, so it would otherwise sit idle while the frame is recorded.
    fn waits_at_submit(&self) -> bool {
        matches!(
            (self.gpu_ms, self.refresh.and_then(|(period, _)| period)),
            (Some(gpu), Some(period)) if gpu >= GPU_BOUND * period
        )
    }
}

impl Renderer {
    /// A window on Windows' Vulkan with VSync (FIFO), whose swapchain has wgpu's acquire fence.
    fn vsync_window(&self) -> bool {
        cfg!(target_os = "windows")
            && self.surface.is_some()
            && self.config.present_mode == wgpu::PresentMode::Fifo
            && self.info.backend == wgpu::Backend::Vulkan
    }
    /// Before the frame's acquire: where it waits for the swapchain image.
    pub(super) fn pace_vsync(&mut self, frame_generation: bool) {
        // What submissions this thread did not make waited (the present's own, a present
        // thread's) is counted where it was waited for.
        let _ = wgpu::hal::vulkan::take_acquire_waited();
        if self
            .vsync
            .refresh
            .is_none_or(|(_, read)| read.elapsed() >= REFRESH_CHECK)
        {
            let period = (self.window.current_monitor())
                .and_then(|m| m.refresh_rate_millihertz())
                .filter(|&mhz| mhz > 0)
                .map(|mhz| 1_000_000.0 / mhz as f32);
            self.vsync.refresh = Some((period, Instant::now()));
        }
        let at_submit = !frame_generation && self.vsync_window() && self.vsync.waits_at_submit();
        wgpu::hal::vulkan::set_acquire_wait_at_submit(at_submit);
    }
    /// After a window frame is submitted and presented: with VSync, at most one frame stays on
    /// the GPU while the next is made.
    pub(super) fn vsync_submitted(&mut self, submission: wgpu::SubmissionIndex, generated: bool) {
        if generated || self.paced_elsewhere || !self.vsync_window() {
            self.vsync.in_flight.clear();
            return;
        }
        self.vsync.in_flight.push_back(submission);
        while self.vsync.in_flight.len() > 1 {
            let index = self.vsync.in_flight.pop_front();
            let _ = self.device.poll(wgpu::PollType::Wait {
                submission_index: index,
                timeout: Some(Duration::from_secs(1)),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pacing(gpu: &[f32], refresh_hz: Option<f32>) -> Pacing {
        let mut p = Pacing::default();
        p.note_gpu(gpu);
        p.refresh = Some((refresh_hz.map(|hz| 1000.0 / hz), Instant::now()));
        p
    }

    #[test]
    fn the_wait_moves_to_the_submission_only_when_the_gpu_is_the_slower_side() {
        // 4.7 ms of GPU work on a 240 Hz display (4.17 ms a refresh): the GPU can't keep up.
        assert!(pacing(&[4.7; 30], Some(240.0)).waits_at_submit());
        // The same frames on a 144 Hz display (6.9 ms) leave the GPU time to spare.
        assert!(!pacing(&[4.7; 30], Some(144.0)).waits_at_submit());
        // One slow frame among fast ones does not move it.
        let mut frames = vec![2.0; 30];
        frames.push(9.0);
        assert!(!pacing(&frames, Some(240.0)).waits_at_submit());
        // Without GPU timestamps or a known refresh rate, the acquire waits as wgpu does.
        assert!(!pacing(&[], Some(240.0)).waits_at_submit());
        assert!(!pacing(&[4.7; 30], None).waits_at_submit());
    }
}
