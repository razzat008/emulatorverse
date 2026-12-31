use emulatorverse_machine_toy::{boot, DEMO};
use std::io::{self, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let image = match (args.next(), args.next()) {
        (None, None) => DEMO,
        (Some(path), None) => std::fs::read(path)?
            .try_into()
            .map_err(|_| "expected a 256-byte ROM")?,
        _ => return Err("usage: emulatorverse-machine-toy [ROM]".into()),
    };
    let mut machine = boot(image);
    let mut stdout = io::stdout().lock();
    while !machine.devices.halted {
        if machine.cycles() >= 1_000_000 {
            return Err("ROM did not halt within one million cycles".into());
        }
        let pc = machine.cpu.pc;
        machine
            .step()
            .map_err(|e| format!("CPU error at ${pc:04X}: {e:?}"))?;
        if !machine.devices.output.is_empty() {
            stdout.write_all(&machine.devices.output)?;
            machine.devices.output.clear();
        }
    }
    stdout.flush()?;
    Ok(())
}
