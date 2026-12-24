mod capture;
mod game;
mod view;
mod world;

use eframe::egui;
use view::{Bloodline, WINDOW};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut art = false;
    let mut output = None;
    let mut frames = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--art" => art = true,
            "--headless-render" => output = Some(args.next().ok_or("missing output PNG")?),
            "--frames" => {
                frames = Some(
                    args.next()
                        .ok_or("missing frame count")?
                        .parse::<std::num::NonZeroU32>()?
                        .get(),
                )
            }
            _ => return Err(format!("Unknown argument: {arg}").into()),
        }
    }
    if let Some(path) = output {
        return capture::save(&path, art, frames.unwrap_or(1));
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(WINDOW)
            .with_min_inner_size([600., 400.]),
        ..Default::default()
    };
    eframe::run_native(
        "Bloodline",
        options,
        Box::new(move |cc| {
            Ok(Box::new(
                Bloodline::new(&cc.egui_ctx, art).with_frame_limit(frames),
            ))
        }),
    )?;
    Ok(())
}
