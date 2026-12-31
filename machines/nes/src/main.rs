use emulatorverse_machine_nes::{boot, demo, run_frame};
fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let rom = match args.next().as_deref() {
        None | Some("--demo") => demo(),
        Some(path) => std::fs::read(path).map_err(|e| e.to_string())?,
    };
    let frames = args
        .next()
        .unwrap_or_else(|| "120".into())
        .parse::<u64>()
        .map_err(|_| "expected frame count")?;
    let mut nes = boot(&rom).map_err(|e| format!("{e:?}"))?;
    let mut samples = 0;
    for _ in 0..frames {
        run_frame(&mut nes).map_err(|e| format!("{e:?} near ${:04X}", nes.cpu.pc))?;
        samples += nes.devices.take_audio().len();
    }
    println!(
        "frames={frames} cycles={} PC=${:04X} audio_samples={samples}",
        nes.cycles(),
        nes.cpu.pc
    );
    Ok(())
}
