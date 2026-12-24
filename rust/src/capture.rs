//! Render the same egui frame as the desktop app without creating a native window.
use crate::view::{Bloodline, WINDOW};
use eframe::{
    egui,
    egui_wgpu::{Renderer, RendererOptions, ScreenDescriptor},
    wgpu::*,
};
use std::error::Error;

const SCALE: f32 = 2.;
const BYTES_PER_PIXEL: u32 = 4;

pub fn save(path: &str, art: bool, frames: u32) -> Result<(), Box<dyn Error>> {
    let instance = Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions::default()))?;
    let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor::default()))?;
    let width = (WINDOW.x * SCALE) as u32;
    let height = (WINDOW.y * SCALE) as u32;
    let screen = ScreenDescriptor {
        size_in_pixels: [width, height],
        pixels_per_point: SCALE,
    };
    let format = TextureFormat::Rgba8Unorm;
    let texture = device.create_texture(&TextureDescriptor {
        label: Some("Preview"),
        size: Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let target = texture.create_view(&TextureViewDescriptor::default());
    let mut renderer = Renderer::new(&device, format, RendererOptions::default());
    let ctx = egui::Context::default();
    let mut app = Bloodline::new(&ctx, art);
    for _ in 0..frames {
        let mut input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, WINDOW)),
            ..Default::default()
        };
        input
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .native_pixels_per_point = Some(SCALE);
        let mut output = ctx.run_ui(input, |ui| app.draw(ui));
        for (id, delta) in &output.textures_delta.set {
            for update in delta {
                renderer.update_texture(&device, &queue, *id, update);
            }
        }
        let paint = ctx.tessellate(output.shapes, output.pixels_per_point);
        let mut encoder = device.create_command_encoder(&Default::default());
        let commands = renderer.update_buffers(&device, &queue, &mut encoder, &paint, &screen);
        let pass = encoder.begin_render_pass(&RenderPassDescriptor {
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &target,
                resolve_target: None,
                depth_slice: None,
                ops: Operations {
                    load: LoadOp::Clear(Color::BLACK),
                    store: StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        renderer.render(&mut pass.forget_lifetime(), &paint, &screen);
        queue.submit(commands.into_iter().chain([encoder.finish()]));
        for id in &output.textures_delta.free {
            renderer.free_texture(id);
        }
        output.textures_delta.clear();
    }
    // GPU copies require aligned rows. PNG expects packed pixels.
    let row = width * BYTES_PER_PIXEL;
    let stride = row.next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = device.create_buffer(&BufferDescriptor {
        label: Some("Preview readback"),
        size: u64::from(stride) * u64::from(height),
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        TexelCopyBufferInfo {
            buffer: &buffer,
            layout: TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(stride),
                rows_per_image: None,
            },
        },
        texture.size(),
    );
    queue.submit([encoder.finish()]);
    let (send, recv) = std::sync::mpsc::channel();
    buffer.slice(..).map_async(MapMode::Read, move |result| {
        let _ = send.send(result);
    });
    device.poll(PollType::wait_indefinitely())?;
    recv.recv()??;
    let bytes = buffer.slice(..).get_mapped_range()?;
    let pixels: Vec<u8> = bytes
        .chunks_exact(stride as usize)
        .flat_map(|line| &line[..row as usize])
        .copied()
        .collect();
    image::save_buffer(path, &pixels, width, height, image::ColorType::Rgba8)?;
    Ok(())
}
