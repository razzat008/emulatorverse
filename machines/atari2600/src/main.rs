use emulatorverse_machine_atari2600::{boot, demo, run_frame, WIDTH};

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let image = match args.next().as_deref() {
        None | Some("--demo") => demo().to_vec(),
        Some(path) => std::fs::read(path).map_err(|e| e.to_string())?,
    };
    let count = args
        .next()
        .unwrap_or_else(|| "1".into())
        .parse::<u32>()
        .map_err(|_| "expected a positive frame count")?;
    if count == 0 || args.next().is_some() {
        return Err("usage: emulatorverse-machine-atari2600 [--demo|ROM] [frames]".into());
    }
    let mut machine = boot(&image).map_err(|e| format!("{e:?}"))?;
    for _ in 0..count {
        run_frame(&mut machine).map_err(|e| format!("{e:?} at ${:04X}", machine.cpu.pc))?;
    }
    for strip in machine.devices.pixels().chunks(WIDTH * 6) {
        let line: String = strip[..WIDTH]
            .chunks(4)
            .map(|p| {
                let level = (p[0] & 14) >> 1;
                [' ', ' ', ':', '-', '=', '+', '*', '#'][level as usize]
            })
            .collect();
        println!("{line}");
    }
    eprintln!(
        "frames={} cycles={}",
        machine.devices.frame(),
        machine.cycles()
    );
    Ok(())
}
