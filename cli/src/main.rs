//! Console prototype of Micferry.

use clap::Parser;
use micferry_core::audio::{AudioSource, MicInfo, Tone};
use micferry_core::deploy::{Agents, REMOVE_SCRIPT, install_command};
use micferry_core::login::{self, InstallError, LoginError, Question};
use micferry_core::session::{Options, Session, Status, Stopped};
use micferry_core::transport::{ConnectError, SshTransport, Transport};
use std::io::{IsTerminal, Write};
use std::path::PathBuf;
use std::process::{ExitCode, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// Use your local microphone with Claude Code on a remote Linux machine.
///
/// Not affiliated with Anthropic.
#[derive(Parser)]
#[command(name = "micferry", version = version())]
struct Args {
    /// SSH alias or user@host, exactly as in `ssh <host>`
    #[arg(long, value_name = "ALIAS", required_unless_present_any = ["list_mics", "test_mic"])]
    host: Option<String>,

    /// Show available microphones and exit
    #[arg(long)]
    list_mics: bool,

    /// Show the loudness of the microphone without connecting anywhere
    #[arg(long)]
    test_mic: bool,

    /// Microphone name, or a part of it; the system default if omitted
    #[arg(long, value_name = "NAME")]
    mic: Option<String>,

    /// Keep the microphone on all the time, if the start of a phrase gets lost
    #[arg(long)]
    always_on: bool,

    /// Send a test tone instead of the microphone
    #[arg(long, value_name = "HZ", conflicts_with = "mic")]
    tone: Option<f32>,

    /// Remove everything Micferry installed on the server
    #[arg(long, requires = "host", conflicts_with_all = ["test_mic", "list_mics"])]
    remove: bool,

    /// Micferry's own SSH key, used if the file exists
    #[arg(long, value_name = "FILE", requires = "host")]
    key: Option<PathBuf>,

    /// Log in once and leave the key from --key on the server. Reads answers,
    /// one per line, from the standard input
    #[arg(long, requires_all = ["host", "key"], conflicts_with_all = ["remove", "install"])]
    login: bool,

    /// Install packages on the server. Reads the sudo password from the
    /// standard input
    #[arg(long, value_name = "PACKAGE", num_args = 1.., requires = "host")]
    install: Vec<String>,
}

/// Test builds also carry the commit they were made from.
fn version() -> String {
    let version = env!("CARGO_PKG_VERSION");
    match option_env!("MICFERRY_COMMIT").and_then(|c| c.get(..12)) {
        Some(commit) => format!("{version} ({commit})"),
        None => version.into(),
    }
}

fn main() -> ExitCode {
    if let Some(code) = login::answer_ssh() {
        return code;
    }
    match run(&Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("\n{why}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &Args) -> Result<(), String> {
    if args.list_mics {
        for mic in microphones()? {
            let mark = if mic.is_default { "  (default)" } else { "" };
            println!("{}{mark}", mic.name);
        }
        return Ok(());
    }

    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    ctrlc::set_handler(move || flag.store(true, Ordering::Relaxed)).map_err(|e| e.to_string())?;

    if args.test_mic {
        return test_mic(source(args)?.as_mut(), &stop);
    }

    let host = args.host.as_deref().expect("required by clap");
    let mut transport = SshTransport::new(host)?;
    if let Some(key) = &args.key {
        transport = transport.with_key(key.clone());
    }
    if args.login {
        return log_in(&transport, args.key.as_ref().expect("required by clap"));
    }
    if !args.install.is_empty() {
        return install(host, &transport, &args.install);
    }
    if args.remove {
        return remove(host, &transport);
    }

    let mut source = source(args)?;
    let mut screen = Screen::default();
    println!("Connecting to {host}. Press Ctrl+C to stop.");
    let stopped = Session {
        transport: &transport,
        agents: &Agents::load()?,
        source: source.as_mut(),
        options: Options {
            always_on: args.always_on,
        },
        stop: &stop,
        on_status: &mut |s| screen.show(&s),
    }
    .run();
    screen.clear();
    explain(host, &transport, stopped)
}

#[cfg(any(target_os = "macos", windows))]
fn microphones() -> Result<Vec<MicInfo>, String> {
    let mics = micferry_core::audio::list_microphones()?;
    if mics.is_empty() {
        return Err("No microphone found. Connect one and try again.".into());
    }
    Ok(mics)
}

#[cfg(not(any(target_os = "macos", windows)))]
fn microphones() -> Result<Vec<MicInfo>, String> {
    Err("Micferry cannot use a microphone on this system yet. Run it on macOS or Windows.".into())
}

fn source(args: &Args) -> Result<Box<dyn AudioSource>, String> {
    if let Some(hz) = args.tone {
        return Ok(Box::new(Tone::new(hz)));
    }
    let mics = microphones()?;
    let name = match &args.mic {
        Some(wanted) => Some(find_mic(&mics, wanted)?),
        None => None,
    };
    let shown = name.as_deref().or_else(|| {
        let default = mics.iter().find(|m| m.is_default);
        default.map(|m| m.name.as_str())
    });
    println!("Microphone: {}", shown.unwrap_or("system default"));
    Ok(microphone(name))
}

#[cfg(any(target_os = "macos", windows))]
fn microphone(name: Option<String>) -> Box<dyn AudioSource> {
    Box::new(micferry_core::audio::Microphone::new(name))
}

#[cfg(not(any(target_os = "macos", windows)))]
fn microphone(_: Option<String>) -> Box<dyn AudioSource> {
    unreachable!("there are no microphones to choose from")
}

/// Exact name first, then a unique part of it in any letter case.
fn find_mic(mics: &[MicInfo], wanted: &str) -> Result<String, String> {
    if mics.iter().any(|m| m.name == wanted) {
        return Ok(wanted.into());
    }
    let lower = wanted.to_lowercase();
    let mut found = mics
        .iter()
        .filter(|m| m.name.to_lowercase().contains(&lower));
    match (found.next(), found.next()) {
        (Some(one), None) => Ok(one.name.clone()),
        (None, _) => Err(format!(
            "There is no microphone named \"{wanted}\". See the list: micferry --list-mics"
        )),
        _ => Err(format!(
            "Several microphones match \"{wanted}\". Use the full name from: micferry --list-mics"
        )),
    }
}

fn test_mic(source: &mut dyn AudioSource, stop: &AtomicBool) -> Result<(), String> {
    use micferry_core::audio::Captured;
    println!("Say something. Press Ctrl+C to stop.");
    let (tx, rx) = std::sync::mpsc::channel();
    let tx = std::sync::Mutex::new(tx);
    source.start(Arc::new(move |captured| {
        let _ = tx.lock().unwrap().send(captured);
    }));
    let mut screen = Screen::default();
    let mut samples = Vec::new();
    while !stop.load(Ordering::Relaxed) {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(Captured::Samples(s)) => {
                samples.extend(s);
                if samples.len() >= 1_600 {
                    let level = micferry_core::resample::rms(&samples);
                    screen.show(&Status::Level(level));
                    samples.clear();
                }
            }
            Ok(Captured::Problem(why)) => screen.show(&Status::MicProblem(why)),
            Err(_) => {}
        }
    }
    source.stop();
    screen.clear();
    Ok(())
}

fn read_answer() -> Option<String> {
    let mut line = String::new();
    let read = std::io::stdin().read_line(&mut line);
    (read.ok()? > 0).then(|| line.trim_end_matches(['\r', '\n']).to_owned())
}

fn log_in(transport: &SshTransport, key: &std::path::Path) -> Result<(), String> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let done = login::log_in(transport, &me, key, &|question, again| {
        if again {
            println!("Wrong, once more.");
        }
        match question {
            Question::NewServer { fingerprint } => {
                println!("New server, fingerprint {fingerprint}. Type yes if it is right:");
            }
            Question::Passphrase => println!("Passphrase of your key:"),
            Question::Password => println!("Password on the server:"),
            Question::Other(text) => println!("{text}"),
        }
        read_answer()
    });
    match done {
        Ok(()) => println!("Logged in."),
        Err(LoginError::Cancelled) => return Err("Cancelled.".into()),
        Err(LoginError::Connect(why)) => return Err(advice("", &why)),
        Err(LoginError::Local(why)) => return Err(why),
    }
    Ok(())
}

fn install(host: &str, transport: &dyn Transport, packages: &[String]) -> Result<(), String> {
    let password = read_answer().unwrap_or_default();
    login::install(transport, packages, &password).map_err(|why| match why {
        InstallError::WrongPassword => "The password is wrong.".into(),
        InstallError::NotAdmin => "This user may not install programs.".into(),
        InstallError::Connect(why) => advice(host, &why),
        InstallError::Failed(why) => format!("Installation failed: {why}"),
    })?;
    println!("Installed.");
    Ok(())
}

fn remove(host: &str, transport: &dyn Transport) -> Result<(), String> {
    let output = transport
        .command(REMOVE_SCRIPT)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("Cannot run ssh: {e}"))?;
    print!("{}", String::from_utf8_lossy(&output.stdout));
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    if output.status.code() == Some(255) {
        return Err(advice(host, &ConnectError::from_ssh_stderr(&stderr)));
    }
    Err(stderr.trim().into())
}

/// One line that is redrawn while levels change; plain lines otherwise.
#[derive(Default)]
struct Screen {
    meter: bool,
}

impl Screen {
    fn clear(&mut self) {
        if std::mem::take(&mut self.meter) {
            print!("\r\x1b[K");
            let _ = std::io::stdout().flush();
        }
    }

    fn show(&mut self, status: &Status) {
        if let Status::Level(level) = status {
            if std::io::stdout().is_terminal() {
                print!("\r  {}", meter(*level));
                let _ = std::io::stdout().flush();
                self.meter = true;
            }
            return;
        }
        self.clear();
        match status {
            Status::Connecting => println!("… Connecting"),
            Status::Installing => println!("… Installing the Linux part on the server"),
            Status::Ready { command } => {
                println!("✓ Ready. On the server run: {command} (microphone is off)");
            }
            Status::Recording => println!("● Claude Code is listening, microphone is on"),
            Status::MicProblem(why) => println!("! Microphone: {why}. Trying again"),
            Status::MicSilent => println!("! Only silence comes from the microphone. {SILENT}"),
            Status::Reconnecting { why, delay } => {
                println!("! {} Next attempt in {} s", short(why), delay.as_secs())
            }
            Status::Level(_) => unreachable!("handled above"),
        }
    }
}

const SILENT: &str = if cfg!(target_os = "macos") {
    "Allow it for your terminal in System Settings → Privacy & Security → Microphone, \
     then restart the terminal"
} else {
    "Check that it is not muted and that apps may use it in Settings → Privacy → Microphone"
};

fn meter(level: f32) -> String {
    const WIDTH: usize = 30;
    // From -60 dB (silence) to 0 dB.
    let db = 20.0 * level.max(1e-6).log10();
    let filled = ((db + 60.0) / 60.0 * WIDTH as f32).clamp(0.0, WIDTH as f32) as usize;
    format!("[{}{}]", "█".repeat(filled), "·".repeat(WIDTH - filled))
}

fn short(why: &ConnectError) -> String {
    match why {
        ConnectError::BadAddress => "The server address was not found.".into(),
        ConnectError::Unreachable => "The server cannot be reached.".into(),
        ConnectError::Denied => "The server refused the login.".into(),
        ConnectError::HostKeyChanged => "The server's key has changed.".into(),
        ConnectError::HostKeyUnknown => "This server is not known yet.".into(),
        ConnectError::NotLinux => "This is Windows, not Linux.".into(),
        ConnectError::NoSsh => "The ssh program was not found.".into(),
        ConnectError::Lost(why) => format!("Connection lost: {}.", why.trim_end_matches('.')),
    }
}

fn advice(host: &str, why: &ConnectError) -> String {
    let what = short(why);
    let todo = match why {
        ConnectError::BadAddress => {
            format!("Check the name. This command must work in a terminal: ssh {host}")
        }
        ConnectError::Denied | ConnectError::HostKeyUnknown => format!(
            "Run this in a terminal, log in or confirm the server once, and try again: ssh {host}\n\
             If it asks for a key passphrase, add the key to ssh-agent first (ssh-add)."
        ),
        ConnectError::HostKeyChanged => format!(
            "Either the server was reinstalled, or somebody is intercepting the connection.\n\
             Ask the owner of the server. Details: ssh {host}"
        ),
        ConnectError::NotLinux => {
            "The connection must lead to WSL, not to Windows itself. Check the port.".into()
        }
        ConnectError::NoSsh => "Install OpenSSH and try again.".into(),
        ConnectError::Unreachable | ConnectError::Lost(_) => {
            "Check that the server is turned on and the network works.".into()
        }
    };
    format!("{what}\n{todo}")
}

fn explain(host: &str, transport: &dyn Transport, stopped: Stopped) -> Result<(), String> {
    match stopped {
        Stopped::ByUser => {
            println!("Stopped.");
            Ok(())
        }
        Stopped::Replaced => Err(
            "The microphone of another device is in use now, so this one was turned off.".into(),
        ),
        Stopped::MissingPackages(packages) => {
            let Some(install) = install_command(&packages) else {
                return Err("The server asked for packages with impossible names.".into());
            };
            Err(format!(
                "Some packages are missing on the server. Install them with this command:\n\n  {}\n\n\
             Then start Micferry again.",
                transport.interactive(&install)
            ))
        }
        Stopped::Connect(why) => Err(advice(host, &why)),
        Stopped::Agent(why) => Err(format!("The Linux part cannot work: {why}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_microphone_by_part_of_the_name() {
        let mics: Vec<MicInfo> = ["MacBook Microphone", "USB Mic", "USB Mic Pro"]
            .map(|n| MicInfo {
                name: n.into(),
                is_default: false,
            })
            .into();
        assert_eq!(find_mic(&mics, "macbook").unwrap(), "MacBook Microphone");
        assert_eq!(find_mic(&mics, "USB Mic").unwrap(), "USB Mic");
        assert!(find_mic(&mics, "usb").is_err());
        assert!(find_mic(&mics, "phone 5").is_err());
    }

    #[test]
    fn meter_has_constant_width() {
        for level in [0.0, 0.001, 0.1, 1.0, 5.0] {
            assert_eq!(meter(level).chars().count(), 32);
        }
    }

    #[test]
    fn arguments_are_valid() {
        use clap::CommandFactory;
        Args::command().debug_assert();
    }
}
