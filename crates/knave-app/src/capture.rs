//! Debug-build frame readback for visual checks where the display server cannot
//! screenshot Vulkan output, such as Xvfb.
//!
//! Set `KNAVE_APP_CAPTURE_REQUEST` to a file path before starting the application.
//! Writing an output PNG path into that file captures the next drawn frame and
//! removes the file. Release builds never capture.
use crate::AppResult;
use std::{ffi::OsString, path::Path};

fn request() -> Option<OsString> {
    cfg!(debug_assertions)
        .then(|| std::env::var_os("KNAVE_APP_CAPTURE_REQUEST"))
        .flatten()
}

/// Whether surfaces need `COPY_SRC` so frames can be read back.
pub fn enabled() -> bool {
    request().is_some()
}

/// Write `texture` to the requested PNG, if a capture was requested.
pub fn frame(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    config: &wgpu::SurfaceConfiguration,
    texture: &wgpu::Texture,
) {
    if let Some(request) = request()
        && let Ok(path) = std::fs::read_to_string(&request)
    {
        let _ = std::fs::remove_file(&request);
        if let Err(error) = write_png(device, queue, config, texture, Path::new(path.trim())) {
            log::warn!("frame capture: {error}");
        }
    }
}

fn write_png(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    config: &wgpu::SurfaceConfiguration,
    texture: &wgpu::Texture,
    path: &Path,
) -> AppResult {
    let (width, height) = (config.width, config.height);
    let pitch = (width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("knave-app-capture"),
        size: u64::from(pitch) * u64::from(height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(pitch),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    let slice = buffer.slice(..);
    let (sender, receiver) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = sender.send(result);
    });
    device.poll(wgpu::PollType::wait_indefinitely())?;
    receiver.recv()??;
    let mapped = slice.get_mapped_range()?;
    let mut pixels = Vec::with_capacity(width as usize * height as usize * 4);
    for row in mapped.chunks(pitch as usize) {
        pixels.extend_from_slice(&row[..width as usize * 4]);
    }
    if matches!(
        config.format.remove_srgb_suffix(),
        wgpu::TextureFormat::Bgra8Unorm
    ) {
        for pixel in pixels.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
    }
    let mut png = png::Encoder::new(std::fs::File::create(path)?, width, height);
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    png.write_header()?.write_image_data(&pixels)?;
    Ok(())
}
