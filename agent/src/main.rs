//! The Linux side of Micferry. The client installs and starts it over SSH.
//!
//! It runs a private PulseAudio server with a virtual microphone and never
//! touches the system sound, WSLg or `~/.asoundrc`.

#[cfg(target_os = "linux")]
mod install;
#[cfg(target_os = "linux")]
mod pulse;
#[cfg(target_os = "linux")]
mod serve;

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    use std::process::ExitCode;

    let paths = match install::Paths::from_env() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("micferry-agent: {e}");
            return ExitCode::FAILURE;
        }
    };
    let result = match std::env::args().nth(1).as_deref() {
        Some("setup") => install::setup(&paths).map(drop),
        Some("serve") => serve::serve(&paths),
        Some("remove") => install::remove(&paths),
        Some("--version") => {
            println!("micferry-agent {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        _ => Err("usage: micferry-agent setup | serve | remove | --version".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("micferry-agent: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("micferry-agent runs only on Linux");
    std::process::exit(1);
}
