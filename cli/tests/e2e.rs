//! The whole chain without hardware: the real client, OpenSSH, the agent,
//! PulseAudio and `arecord` started through `claude-voice`.
//!
//! Every connection gets its own `sshd` in inetd mode, so no port is opened
//! and nothing of the current user is touched: HOME is a temporary directory.
//!
//! Needs pulseaudio, pulseaudio-utils, libasound2-plugins, alsa-utils and
//! openssh-server. Build the agent first: `cargo build -p micferry-agent`.
#![cfg(target_os = "linux")]

use std::fs;
use std::io::{BufRead, BufReader};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

const RATE: usize = 16_000;

/// A temporary "server" reachable as `ssh box`.
struct Server {
    root: PathBuf,
}

impl Server {
    /// `None` (skip) if the tools are absent, unless CI demands them.
    fn new(name: &str) -> Option<Self> {
        let path = std::env::var("PATH").unwrap();
        Self::with_path(name, &path)
    }

    fn with_path(name: &str, remote_path: &str) -> Option<Self> {
        let lacking: Vec<_> = ["pulseaudio", "pactl", "pacat", "arecord", "ssh-keygen"]
            .into_iter()
            .filter(|p| find(p).is_none())
            .collect();
        if !lacking.is_empty() || !Path::new("/usr/sbin/sshd").exists() {
            let required = std::env::var_os("MICFERRY_REQUIRE_E2E").is_some();
            assert!(!required, "not installed: {lacking:?} or sshd");
            eprintln!("SKIPPED: not installed: {lacking:?} or sshd");
            return None;
        }

        let root = std::env::temp_dir().join(format!("mf-{name}-{}", std::process::id()));
        fs::create_dir_all(root.join("bin")).unwrap();
        let s = Self { root };
        let at = |f: &str| s.root.join(f).display().to_string();
        for key in ["host", "user"] {
            let made = Command::new("ssh-keygen")
                .args(["-q", "-t", "ed25519", "-N", "", "-f", &at(key)])
                .status();
            assert!(made.unwrap().success());
        }
        fs::copy(at("user.pub"), at("authorized_keys")).unwrap();
        let host_key = fs::read_to_string(at("host.pub")).unwrap();
        fs::write(at("known_hosts"), format!("box {host_key}")).unwrap();
        fs::write(
            at("sshd_config"),
            format!(
                "HostKey {}\nAuthorizedKeysFile {}\nStrictModes no\nUsePAM no\nPidFile none\n\
                 PasswordAuthentication no\nSetEnv HOME={} PATH={remote_path}\n",
                at("host"),
                at("authorized_keys"),
                s.root.display(),
            ),
        )
        .unwrap();
        fs::write(
            at("ssh_config"),
            format!(
                "Host box\n  ProxyCommand /usr/sbin/sshd -i -f {}\n  IdentityFile {}\n  \
                 IdentitiesOnly yes\n  UserKnownHostsFile {}\n  \
                 RemoteCommand echo must-be-overridden\n  RequestTTY force\n",
                at("sshd_config"),
                at("user"),
                at("known_hosts"),
            ),
        )
        .unwrap();
        s.script(
            "ssh",
            &format!("exec {} -F {} \"$@\"", find("ssh")?, at("ssh_config")),
        );
        s.script("claude", "exec arecord \"$@\"");
        let arch = std::env::consts::ARCH;
        fs::copy(agent(), s.root.join(format!("micferry-agent-{arch}"))).unwrap();
        Some(s)
    }

    fn script(&self, name: &str, body: &str) {
        let path = self.root.join("bin").join(name);
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn path(&self) -> String {
        let path = std::env::var("PATH").unwrap();
        format!("{}:{path}", self.root.join("bin").display())
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_micferry"));
        cmd.args(["--host", "box"])
            .args(args)
            .env("PATH", self.path())
            .env("MICFERRY_AGENT_DIR", &self.root);
        cmd
    }

    fn client(&self, args: &[&str]) -> Client {
        let mut child = self
            .command(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let (tx, lines) = channel();
        let out = child.stdout.take().unwrap();
        let err = child.stderr.take().unwrap();
        for pipe in [
            Box::new(out) as Box<dyn std::io::Read + Send>,
            Box::new(err),
        ] {
            let tx = tx.clone();
            std::thread::spawn(move || {
                for line in BufReader::new(pipe).lines().map_while(Result::ok) {
                    println!("  client: {line}");
                    let _ = tx.send(line);
                }
            });
        }
        Client { child, lines }
    }

    /// Records like Claude Code does: through `claude-voice`.
    fn record(&self, seconds: u32) -> Vec<i16> {
        let started = Instant::now();
        let out = self.recorder(seconds).output().unwrap();
        // A longer wait means that sound was lost before the recording began.
        let extra = started.elapsed().as_millis() as i64 - i64::from(seconds) * 1_000;
        println!("  recording of {seconds} s took {extra} ms more");
        assert!(extra < 500, "the start of a phrase would be lost");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "arecord: {stderr}");
        samples(&out.stdout)
    }

    /// `claude-voice`, or our other name if that one is taken.
    fn launcher(&self) -> PathBuf {
        let bin = self.root.join(".local/bin");
        let other = bin.join("claude-micferry");
        if other.exists() {
            return other;
        }
        bin.join("claude-voice")
    }

    fn recorder(&self, seconds: u32) -> Command {
        let mut cmd = Command::new(self.launcher());
        cmd.args(["-q", "-t", "raw", "-f", "S16_LE", "-r", "16000", "-c", "1"])
            .args(["-d", &seconds.to_string()])
            .env("HOME", &self.root)
            .env("PATH", self.path());
        cmd
    }

    /// Processes that mention this server on the command line.
    fn processes(&self, filter: &str) -> Vec<(i32, String)> {
        let root = self.root.to_str().unwrap();
        let mut found = Vec::new();
        for entry in fs::read_dir("/proc").unwrap().flatten() {
            let Ok(pid) = entry.file_name().to_string_lossy().parse() else {
                continue;
            };
            let env = fs::read(entry.path().join("environ")).unwrap_or_default();
            let cmd = fs::read(entry.path().join("cmdline")).unwrap_or_default();
            let cmd = String::from_utf8_lossy(&cmd).replace('\0', " ");
            let ours = cmd.contains(root) || String::from_utf8_lossy(&env).contains(root);
            if ours && cmd.contains(filter) {
                found.push((pid, cmd));
            }
        }
        found
    }

    fn signal(&self, filter: &str, signal: i32) {
        let targets = self.processes(filter);
        assert!(!targets.is_empty(), "no process {filter}");
        for (pid, _) in targets {
            unsafe { libc::kill(pid, signal) };
        }
    }

    fn assert_nothing_runs(&self) {
        let until = Instant::now() + Duration::from_secs(3);
        while !self.processes("").is_empty() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(50));
        }
        assert_eq!(self.processes(""), [], "processes were left behind");
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        for (pid, _) in self.processes("") {
            unsafe { libc::kill(pid, libc::SIGKILL) };
        }
        let _ = fs::remove_dir_all(&self.root);
    }
}

struct Client {
    child: Child,
    lines: Receiver<String>,
}

impl Client {
    fn expect(&self, text: &str) {
        self.expect_within(text, 20);
    }

    fn expect_within(&self, text: &str, seconds: u64) {
        let until = Instant::now() + Duration::from_secs(seconds);
        loop {
            let left = until.saturating_duration_since(Instant::now());
            match self.lines.recv_timeout(left) {
                Ok(line) if line.contains(text) => return,
                Ok(_) => {}
                Err(_) => panic!("the client did not say {text:?}"),
            }
        }
    }

    fn quit(mut self) {
        unsafe { libc::kill(self.child.id() as i32, libc::SIGINT) };
        self.expect("Stopped");
        assert!(self.child.wait().unwrap().success());
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn find(program: &str) -> Option<String> {
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|d| d.join(program))
        .find(|p| p.is_file())
        .map(|p| p.display().to_string())
}

fn agent() -> PathBuf {
    if let Some(dir) = std::env::var_os("MICFERRY_AGENT_DIR") {
        return Path::new(&dir).join(format!("micferry-agent-{}", std::env::consts::ARCH));
    }
    let built = Path::new(env!("CARGO_BIN_EXE_micferry")).with_file_name("micferry-agent");
    assert!(built.exists(), "run first: cargo build -p micferry-agent");
    built
}

fn samples(bytes: &[u8]) -> Vec<i16> {
    let (pairs, _) = bytes.as_chunks();
    pairs.iter().map(|&b| i16::from_le_bytes(b)).collect()
}

/// Silent stretches inside the sound.
fn gaps(sound: &[i16]) -> Vec<(usize, usize)> {
    let (mut found, mut from) = (Vec::new(), None);
    for (i, s) in sound.iter().chain([&i16::MAX]).enumerate() {
        match (s.abs_diff(0) < 200, from) {
            (true, None) => from = Some(i),
            (false, Some(start)) => {
                if i - start > 32 {
                    found.push((start / 16, (i - start) / 16));
                }
                from = None;
            }
            _ => {}
        }
    }
    found
}

/// The sound must be the tone from almost the very beginning, without gaps.
fn assert_tone(sound: &[i16], hz: f64) {
    let gaps = gaps(sound);
    let inside = gaps.iter().filter(|(at, _)| *at > 0).count();
    let start = gaps.first().filter(|(at, _)| *at == 0).map_or(0, |g| g.1);
    assert_tail(sound, hz);
    assert!(start < 500, "the tone began only after {start} ms");
    assert_eq!(inside, 0, "gaps: {gaps:?}");
}

/// Checks only pitch and loudness of the last second.
fn assert_tail(sound: &[i16], hz: f64) {
    assert!(sound.len() > RATE, "too short: {}", sound.len());
    let tail = &sound[sound.len() - RATE..];
    let ups = tail.windows(2).filter(|w| w[0] < 0 && w[1] >= 0).count() as f64;
    let sum: f64 = tail.iter().map(|&s| f64::from(s).powi(2)).sum();
    let rms = (sum / RATE as f64).sqrt() / 32_768.0;
    println!("  gaps (start ms, length ms): {:?}", gaps(sound));
    println!("  tone: {ups} Hz, rms {rms:.4}");
    assert!((ups - hz).abs() < 5.0, "pitch {ups}, expected {hz}");
    assert!((rms - 0.3535).abs() < 0.03, "loudness {rms}");
}

#[test]
fn tone_reaches_claude_and_nothing_is_left_behind() {
    let Some(server) = Server::new("tone") else {
        return;
    };
    let client = server.client(&["--tone", "440"]);
    client.expect("Installing");
    client.expect("Ready");

    // The microphone turns on only while somebody records, every time.
    for _ in 0..3 {
        assert_tone(&server.record(2), 440.0);
        client.expect("microphone is on");
        client.expect("microphone is off");
    }

    client.quit();
    server.assert_nothing_runs();
    assert!(!server.root.join(".config").exists(), "user files touched");
    assert!(!server.root.join(".pulse-cookie").exists());

    let removed = server.command(&["--remove"]).output().unwrap();
    assert!(removed.status.success());
    assert!(!server.root.join(".local/share/micferry").exists());
    assert!(!server.root.join(".local/bin/claude-voice").exists());
}

#[test]
fn recovers_after_the_connection_breaks() {
    let Some(server) = Server::new("break") else {
        return;
    };
    let client = server.client(&["--tone", "600"]);
    client.expect("Ready");
    assert_tone(&server.record(2), 600.0);
    let sound_server = server.processes("micferry.pa");
    assert_eq!(sound_server.len(), 1);

    // Break the network in the middle of a recording. The recorder must
    // survive and hear the sound again: Claude Code is not restarted.
    let recorder = server.recorder(6).stdout(Stdio::piped()).spawn().unwrap();
    client.expect("microphone is on");
    std::thread::sleep(Duration::from_millis(500));
    server.signal("-- box", libc::SIGKILL);
    client.expect("Next attempt in 1 s");
    client.expect("microphone is on");
    let out = recorder.wait_with_output().unwrap();
    assert!(out.status.success());
    assert_tail(&samples(&out.stdout), 600.0);

    assert_tone(&server.record(2), 600.0);
    assert_eq!(server.processes("micferry.pa"), sound_server);
    client.quit();
    server.assert_nothing_runs();
}

#[test]
fn notices_a_connection_that_hangs() {
    let Some(server) = Server::new("hang") else {
        return;
    };
    let client = server.client(&["--tone", "500"]);
    client.expect("Ready");
    server.signal("-- box", libc::SIGSTOP);
    client.expect_within("Next attempt", 25);
    client.expect("Ready");
    assert_tone(&server.record(2), 500.0);
    client.quit();
}

#[test]
fn restores_a_killed_sound_server_at_the_same_address() {
    let Some(server) = Server::new("pulse") else {
        return;
    };
    let client = server.client(&["--tone", "700"]);
    client.expect("Ready");
    assert_tone(&server.record(2), 700.0);
    server.signal("micferry.pa", libc::SIGKILL);
    std::thread::sleep(Duration::from_secs(2));
    assert_tone(&server.record(2), 700.0);
    client.quit();
    server.assert_nothing_runs();
}

#[test]
fn leaves_nothing_behind_when_the_sound_server_is_in_trouble() {
    let Some(server) = Server::new("exit") else {
        return;
    };
    // It hangs, so stopping it takes a while.
    let client = server.client(&["--tone", "440"]);
    client.expect("Ready");
    server.signal("micferry.pa", libc::SIGSTOP);
    client.quit();
    server.assert_nothing_runs();

    // It has died, and the exit comes while a new one is being started.
    for delay in [280, 310, 340, 370, 400] {
        let client = server.client(&["--tone", "440"]);
        client.expect("Ready");
        server.signal("micferry.pa", libc::SIGKILL);
        std::thread::sleep(Duration::from_millis(delay));
        client.quit();
        // Give a forgotten server the time to appear.
        std::thread::sleep(Duration::from_millis(500));
        server.assert_nothing_runs();
    }
}

#[test]
fn the_newest_device_wins() {
    let Some(server) = Server::new("two") else {
        return;
    };
    let mut first = server.client(&["--tone", "440"]);
    first.expect("Ready");
    let second = server.client(&["--tone", "880"]);
    second.expect("Ready");
    first.expect("another device");
    assert!(!first.child.wait().unwrap().success());
    assert_tone(&server.record(2), 880.0);
    second.quit();
    server.assert_nothing_runs();
}

#[test]
fn keeps_a_foreign_claude_voice() {
    let Some(server) = Server::new("foreign") else {
        return;
    };
    let bin = server.root.join(".local/bin");
    fs::create_dir_all(&bin).unwrap();
    fs::write(bin.join("claude-voice"), "mine").unwrap();
    let client = server.client(&["--tone", "440"]);
    client.expect("run: claude-micferry");
    assert_tone(&server.record(2), 440.0);
    client.quit();
    let kept = fs::read_to_string(bin.join("claude-voice")).unwrap();
    assert_eq!(kept, "mine");
}

#[test]
fn lists_missing_packages() {
    let tools = std::env::temp_dir().join(format!("mf-tools-{}", std::process::id()));
    fs::create_dir_all(&tools).unwrap();
    for t in ["sh", "cat", "mkdir", "chmod", "mv", "rm", "uname"] {
        let _ = symlink(find(t).unwrap(), tools.join(t));
    }
    if let Some(server) = Server::with_path("bare", tools.to_str().unwrap()) {
        let mut client = server.client(&["--tone", "440"]);
        client.expect("--no-remove pulseaudio pulseaudio-utils");
        assert!(!client.child.wait().unwrap().success());
        server.assert_nothing_runs();
    }
    fs::remove_dir_all(&tools).unwrap();
}

#[test]
fn explains_an_unknown_server() {
    let Some(server) = Server::new("unknown") else {
        return;
    };
    fs::write(server.root.join("known_hosts"), "").unwrap();
    let mut client = server.client(&["--tone", "440"]);
    client.expect("not known yet");
    assert!(!client.child.wait().unwrap().success());
}
