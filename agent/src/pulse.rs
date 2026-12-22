//! A private PulseAudio server with the virtual microphone.

use crate::install::{Paths, Result};
use std::fs;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const SINK: &str = "micferry";
pub const SOURCE: &str = "micferry.monitor";

/// Seconds the server outlives its last client. A short network failure must
/// not break a `claude-voice` that is using it.
const IDLE_SECONDS: u32 = 60;

/// A PulseAudio client tool connected to our server. It dies with the agent.
pub fn tool(paths: &Paths, program: &str) -> Command {
    let mut cmd = Command::new(program);
    cmd.env("PULSE_SERVER", format!("unix:{}", paths.socket().display()))
        .env("PULSE_COOKIE", paths.cookie())
        .env_remove("PULSE_SINK")
        .env_remove("PULSE_SOURCE")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stderr(Stdio::null());
    // SAFETY: prctl is async-signal-safe and touches only the child.
    unsafe {
        cmd.pre_exec(|| {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
            Ok(())
        });
    }
    cmd
}

fn is_running(paths: &Paths) -> bool {
    paths.socket().exists()
        && tool(paths, "pactl")
            .arg("info")
            .stdout(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
}

/// Starts the server unless it is already running.
pub fn ensure_running(paths: &Paths) -> Result<()> {
    if is_running(paths) {
        return Ok(());
    }
    // By default a null sink renders up to two seconds of silence ahead, and
    // whoever starts recording meanwhile loses the beginning of the phrase.
    // `norewinds` limits that to 50 ms, but PulseAudio before 16 lacks it.
    start(paths, "norewinds=1").or_else(|_| start(paths, ""))
}

fn start(paths: &Paths, sink_options: &str) -> Result<()> {
    stop(paths);
    let run = paths.run();
    let script = run.join("micferry.pa");
    let log = run.join("pulse.log");
    let _ = fs::remove_file(&log);
    // Sounds played from claude-voice go to a separate sink. Otherwise they
    // would come back as if they were said into the microphone.
    let config = format!(
        "load-module module-native-protocol-unix auth-cookie-enabled=0 socket=\"{}\"\n\
         load-module module-null-sink sink_name={SINK} format=s16le rate=16000 channels=1 {sink_options}\n\
         load-module module-null-sink sink_name={SINK}_out\n\
         set-default-source {SOURCE}\n\
         set-default-sink {SINK}_out\n",
        paths.socket().display()
    );
    fs::write(&script, config).map_err(|e| format!("cannot write PulseAudio config: {e}"))?;

    let output = Command::new("pulseaudio")
        .args(["-n", "--daemonize=yes", "--use-pid-file=yes"])
        .args(["--disable-shm=yes", "--high-priority=no", "--realtime=no"])
        .arg(format!("--exit-idle-time={IDLE_SECONDS}"))
        .arg("--log-level=error")
        .arg(format!("--log-target=file:{}", log.display()))
        .arg("-F")
        .arg(&script)
        // Keep its files away from the user's ~/.config/pulse.
        .env("HOME", &run)
        .env("PULSE_RUNTIME_PATH", &run)
        .env("PULSE_STATE_PATH", &run)
        .env_remove("PULSE_SERVER")
        .env_remove("DISPLAY")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .current_dir("/")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("cannot start PulseAudio: {e}"))?;

    let deadline = Instant::now() + Duration::from_secs(5);
    while output.status.success() && Instant::now() < deadline {
        if is_running(paths) {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let log = fs::read_to_string(&log).unwrap_or_default();
    let stderr = String::from_utf8_lossy(&output.stderr);
    let why = log.lines().chain(stderr.lines()).next();
    Err(format!(
        "PulseAudio did not start: {}",
        why.unwrap_or("no details")
    ))
}

/// Stops our server, and only ours.
pub fn stop(paths: &Paths) {
    let pid_file = paths.run().join("pid");
    let pid = fs::read_to_string(&pid_file)
        .ok()
        .and_then(|s| s.trim().parse::<libc::pid_t>().ok())
        .filter(|&pid| pid > 1 && is_our_server(paths, pid));
    if let Some(pid) = pid {
        // SAFETY: plain signal to a process that was just identified.
        unsafe { libc::kill(pid, libc::SIGTERM) };
        let deadline = Instant::now() + Duration::from_secs(2);
        while is_our_server(paths, pid) {
            if Instant::now() > deadline {
                // SAFETY: as above.
                unsafe { libc::kill(pid, libc::SIGKILL) };
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    let _ = fs::remove_file(pid_file);
    let _ = fs::remove_file(paths.socket());
}

/// Process ids are reused, so check that this one was started by us.
fn is_our_server(paths: &Paths, pid: libc::pid_t) -> bool {
    let script = paths.run().join("micferry.pa");
    let script = script.as_os_str().as_encoded_bytes();
    fs::read(format!("/proc/{pid}/cmdline"))
        .is_ok_and(|c| c.split(|&b| b == 0).any(|a| a == script))
}

/// Whether anybody records from the virtual microphone right now.
pub fn has_listeners(paths: &Paths) -> bool {
    let list = |what: &str| {
        let out = tool(paths, "pactl").args(["list", "short", what]).output();
        out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default()
    };
    is_listed(&list("sources"), &list("source-outputs"))
}

fn is_listed(sources: &str, outputs: &str) -> bool {
    let column = |line: &str, n: usize| line.split('\t').nth(n).map(str::to_owned);
    let Some(source) = sources
        .lines()
        .find(|l| column(l, 1).as_deref() == Some(SOURCE))
        .and_then(|l| column(l, 0))
    else {
        return false;
    };
    outputs
        .lines()
        .any(|l| column(l, 1).as_deref() == Some(source.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_our_source_counts() {
        let sources = "0\tmicferry.monitor\tmodule-null-sink.c\ts16le 1ch 16000Hz\tIDLE\n\
                       1\tmicferry_out.monitor\tmodule-null-sink.c\ts16le 2ch 44100Hz\tIDLE\n";
        assert!(is_listed(
            sources,
            "7\t0\t3\tprotocol-native.c\tfloat32le 1ch 48000Hz\n"
        ));
        assert!(!is_listed(
            sources,
            "7\t1\t3\tprotocol-native.c\tfloat32le 1ch 48000Hz\n"
        ));
        assert!(!is_listed(sources, ""));
        assert!(!is_listed("", "7\t0\t3\tx\ty\n"));
    }
}
