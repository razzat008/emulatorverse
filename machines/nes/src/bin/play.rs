//! SDL2 player for the NES demo or a user-supplied iNES cartridge.
use emulatorverse_machine_nes::{boot, demo, run_frame, HEIGHT, WIDTH};
use sdl2::{audio::AudioSpecDesired, event::Event, keyboard::Scancode::*, pixels::PixelFormatEnum};
use std::time::{Duration, Instant};

// Approximate the NTSC palette for this display example.
fn rgb(index: u8) -> [u8; 3] {
    let hue = index % 16;
    let l = [65.0, 112.0, 170.0, 220.0][(index / 16) as usize];
    if hue == 0 {
        return [(l + 45.0_f32).min(255.0) as u8; 3];
    }
    if hue >= 13 {
        return [0; 3];
    }
    let angle = f32::from(hue) * std::f32::consts::PI / 6.0;
    [3.7, 0.0, 2.1].map(|p| (l + 85.0 * (angle + p).sin()) as u8)
}

fn main() -> Result<(), String> {
    let rom = match std::env::args_os().nth(1) {
        Some(path) => std::fs::read(path).map_err(|e| e.to_string())?,
        None => demo(),
    };
    let mut nes = boot(&rom).map_err(|e| format!("{e:?}"))?;
    let sdl = sdl2::init()?;
    let window = sdl
        .video()?
        .window("Emulatorverse", WIDTH as u32 * 3, HEIGHT as u32 * 3)
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;
    let mut canvas = window.into_canvas().build().map_err(|e| e.to_string())?;
    let creator = canvas.texture_creator();
    let mut texture = creator
        .create_texture_streaming(PixelFormatEnum::RGB24, WIDTH as u32, HEIGHT as u32)
        .map_err(|e| e.to_string())?;
    let audio = sdl.audio()?.open_queue::<f32, _>(
        None,
        &AudioSpecDesired {
            freq: Some(44100),
            channels: Some(1),
            samples: Some(1024),
        },
    )?;
    audio.resume();
    let mut events = sdl.event_pump()?;
    let palette: [_; 64] = std::array::from_fn(|i| rgb(i as u8));
    let limit = std::env::var("NES_FRAMES")
        .ok()
        .and_then(|s| s.parse().ok());
    let mut deadline = Instant::now();
    loop {
        if events.poll_iter().any(|e| matches!(e, Event::Quit { .. })) {
            break;
        }
        let keys = events.keyboard_state();
        if keys.is_scancode_pressed(Escape) {
            break;
        }
        nes.devices.controllers[0] = [Z, X, RShift, Return, Up, Down, Left, Right]
            .iter()
            .enumerate()
            .fold(0, |v, (i, k)| {
                v | (u8::from(keys.is_scancode_pressed(*k)) << i)
            });
        run_frame(&mut nes).map_err(|e| format!("{e:?} near ${:04X}", nes.cpu.pc))?;
        audio.queue_audio(&nes.devices.take_audio())?;
        texture.with_lock(None, |bytes, pitch| {
            for (y, row) in nes.devices.ppu.pixels.chunks(WIDTH).enumerate() {
                for (x, &index) in row.iter().enumerate() {
                    let i = y * pitch + 3 * x;
                    bytes[i..i + 3].copy_from_slice(&palette[index as usize]);
                }
            }
        })?;
        canvas.copy(&texture, None, None)?;
        canvas.present();
        if limit == Some(nes.devices.ppu.frame) {
            break;
        }
        deadline += Duration::from_secs_f64(1.0 / 60.0988);
        std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
    }
    println!("Displayed {} frames", nes.devices.ppu.frame);
    Ok(())
}
