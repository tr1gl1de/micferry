//! One client session: audio in, events out.

use crate::install::{self, Paths, Result};
use crate::pulse;
use micferry_core::protocol::{Event, FRAME_SAMPLES, Frame, PROTOCOL_VERSION};
use std::collections::VecDeque;
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::os::fd::AsRawFd;
use std::process::{Child, ChildStdin, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Sound that arrives later than this is dropped.
const MAX_LAG_MS: i32 = 1_000;
/// The client pings every few seconds; after this silence it is gone.
const CLIENT_TIMEOUT: Duration = Duration::from_secs(20);

pub fn serve(paths: &Paths) -> Result<()> {
    let missing = install::missing_packages();
    if !missing.is_empty() {
        emit(&Event::MissingPackages(missing));
        return Ok(());
    }
    let started =
        install::setup(paths).and_then(|command| pulse::ensure_running(paths).map(|()| command));
    let command = match started {
        Ok(command) => command,
        Err(why) => {
            emit(&Event::Failed(why));
            return Ok(());
        }
    };

    let id = claim_session(paths)?;
    let last_frame = Mutex::new(Instant::now());
    let player = Arc::new(Player::default());
    // Held while the sound server is being started or stopped. The farewell
    // never lets it go, so nobody can bring the server back after that.
    let server = Mutex::new(());

    std::thread::scope(|s| {
        s.spawn(|| watch_listeners(paths, &id, &server));
        s.spawn(|| player.run(paths));
        s.spawn(|| {
            loop {
                std::thread::sleep(Duration::from_millis(300));
                if !is_active(paths, &id) {
                    // During the farewell this waits until the process ends.
                    let _changing = server.lock().unwrap();
                    emit(&Event::Replaced);
                    std::process::exit(0);
                }
                if last_frame.lock().unwrap().elapsed() > CLIENT_TIMEOUT {
                    std::process::exit(0);
                }
            }
        });

        emit(&Event::Hello {
            protocol: PROTOCOL_VERSION,
            version: env!("CARGO_PKG_VERSION").into(),
            command: command.into(),
        });

        let mut input = io::stdin().lock();
        let mut lag = Lag::default();
        let started = Instant::now();
        let said_bye = loop {
            let frame = Frame::read_from(&mut input);
            *last_frame.lock().unwrap() = Instant::now();
            match frame {
                Ok(Some(Frame::Audio { at_ms, samples })) => {
                    if lag.is_fresh(at_ms, started.elapsed().as_millis() as u32) {
                        player.push(samples);
                    }
                }
                Ok(Some(Frame::Ping)) => emit(&Event::Pong),
                Ok(Some(Frame::Bye)) => break true,
                Ok(None) | Err(_) => break false,
            }
        };
        // Without a goodbye the network failed. The sound server stays for a
        // while, so that a running Claude Code does not notice.
        let _changing = server.lock().unwrap();
        if said_bye && is_active(paths, &id) {
            let _ = fs::remove_file(paths.session());
            pulse::stop(paths);
        }
        // The other threads never finish on their own. Child processes get a
        // signal when we exit.
        std::process::exit(0);
    })
}

/// Reports an event; leaves if nobody is there to hear it.
fn emit(event: &Event) {
    let mut out = io::stdout().lock();
    if writeln!(out, "{}", event.to_line())
        .and_then(|()| out.flush())
        .is_err()
    {
        std::process::exit(0);
    }
}

/// The newest session wins: older ones see that the file has changed.
fn claim_session(paths: &Paths) -> Result<String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let id = format!(
        "{}-{}",
        std::process::id(),
        now.unwrap_or_default().as_nanos()
    );
    let new = paths.run().join(format!("session.{}", std::process::id()));
    fs::write(&new, &id)
        .and_then(|()| fs::rename(&new, paths.session()))
        .map_err(|e| format!("cannot start a session: {e}"))?;
    Ok(id)
}

fn is_active(paths: &Paths, id: &str) -> bool {
    fs::read_to_string(paths.session()).is_ok_and(|s| s == id)
}

/// Tells the client when somebody starts or stops recording.
fn watch_listeners(paths: &Paths, id: &str, server: &Mutex<()>) {
    let mut reported = false;
    loop {
        let (changed, changes) = mpsc::channel();
        let child = pulse::tool(paths, "pactl")
            .arg("subscribe")
            .stdout(Stdio::piped())
            .spawn();
        if let Ok(mut child) = child {
            let lines = BufReader::new(child.stdout.take().expect("piped")).lines();
            std::thread::spawn(move || {
                for line in lines.map_while(io::Result::ok) {
                    if line.contains("source-output") && changed.send(()).is_err() {
                        break;
                    }
                }
            });
            // The first check covers the time before the subscription; the
            // rare later ones are only a safety net.
            let mut wait = Duration::from_millis(300);
            loop {
                let now = pulse::has_listeners(paths);
                if now != reported {
                    reported = now;
                    emit(&Event::Listening(now));
                }
                match changes.recv_timeout(wait) {
                    Ok(()) => while changes.try_recv().is_ok() {},
                    Err(RecvTimeoutError::Timeout) => wait = Duration::from_secs(5),
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
            let _ = child.kill();
            let _ = child.wait();
        }
        // The sound server has gone: bring it back at the same address.
        std::thread::sleep(Duration::from_millis(300));
        let _changing = server.lock().unwrap();
        if !is_active(paths, id) {
            // A newer session takes care of it; this process is about to end.
            continue;
        }
        if let Err(why) = pulse::ensure_running(paths) {
            emit(&Event::Failed(why));
            std::process::exit(0);
        }
    }
}

/// Detects sound that got stuck in the network. Clocks of the two machines
/// differ, so the fastest delivery of the current recording serves as the
/// zero point.
#[derive(Default)]
struct Lag {
    fastest: Option<i32>,
    last_ms: u32,
    last_fresh_ms: u32,
}

impl Lag {
    fn is_fresh(&mut self, sent_ms: u32, now_ms: u32) -> bool {
        // Start over with each recording. Also when everything has been late
        // for a while: then a clock has jumped, for example after sleep.
        if now_ms.wrapping_sub(self.last_ms) > 1_500
            || now_ms.wrapping_sub(self.last_fresh_ms) > 3_000
        {
            self.fastest = None;
        }
        self.last_ms = now_ms;
        // The stamps wrap every 49 days; so does this arithmetic.
        let delay = now_ms.wrapping_sub(sent_ms) as i32;
        let fastest = self
            .fastest
            .map_or(delay, |f| if delay.wrapping_sub(f) < 0 { delay } else { f });
        self.fastest = Some(fastest);
        let fresh = delay.wrapping_sub(fastest) <= MAX_LAG_MS;
        if fresh {
            self.last_fresh_ms = now_ms;
        }
        fresh
    }
}

/// Feeds the virtual microphone through `pacat`.
#[derive(Default)]
struct Player {
    queue: Mutex<VecDeque<Vec<i16>>>,
    ready: Condvar,
}

impl Player {
    fn push(&self, samples: Vec<i16>) {
        let mut queue = self.queue.lock().unwrap();
        let max = MAX_LAG_MS as usize * 16 / FRAME_SAMPLES;
        while queue.len() >= max {
            queue.pop_front();
        }
        queue.push_back(samples);
        self.ready.notify_one();
    }

    fn run(&self, paths: &Paths) {
        // Start early: a running stream also keeps the sink's latency low.
        let mut pacat = start_pacat(paths);
        loop {
            let samples = {
                let queue = self.queue.lock().unwrap();
                let mut queue = self.ready.wait_while(queue, |q| q.is_empty()).unwrap();
                queue.pop_front().expect("not empty")
            };
            let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
            if pacat.is_none() {
                pacat = start_pacat(paths);
            }
            if let Some((child, stdin)) = &mut pacat
                && stdin.write_all(&bytes).is_err()
            {
                let _ = child.kill();
                let _ = child.wait();
                pacat = None;
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
}

fn start_pacat(paths: &Paths) -> Option<(Child, ChildStdin)> {
    let mut child = pulse::tool(paths, "pacat")
        .args(["--playback", "--raw", "--format=s16le", "--rate=16000"])
        .args(["--channels=1", "--latency-msec=80"])
        .arg(format!("--device={}", pulse::SINK))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .ok()?;
    let stdin = child.stdin.take()?;
    // The default pipe hides two seconds of sound, which would become a
    // permanent delay after every network hiccup.
    // SAFETY: a valid descriptor that we own.
    unsafe { libc::fcntl(stdin.as_raw_fd(), libc::F_SETPIPE_SZ, 4096) };
    Some((child, stdin))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn late_sound_is_stale_whatever_the_clocks_say() {
        for offset in [0, 5_000_000, u32::MAX - 11_000, 1 << 31] {
            let mut lag = Lag::default();
            let sent = |t: u32| t.wrapping_add(offset);
            assert!(lag.is_fresh(sent(10_000), 10_050));
            assert!(lag.is_fresh(sent(10_020), 10_900));
            assert!(!lag.is_fresh(sent(10_040), 12_000));
            assert!(lag.is_fresh(sent(12_000), 12_060));
        }
    }

    #[test]
    fn recovers_when_a_clock_jumps() {
        let mut lag = Lag::default();
        assert!((0..100).all(|i| lag.is_fresh(i * 20, i * 20 + 50)));
        // From now on everything looks five seconds late.
        let dropped = (100..400)
            .filter(|i| !lag.is_fresh(i * 20, i * 20 + 5_050))
            .count();
        assert!(dropped < 160, "{dropped}");
    }
}
