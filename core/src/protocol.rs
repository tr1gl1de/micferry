//! Versioned protocol between the client and the Linux agent.
//!
//! Client to agent (the agent's stdin): binary frames
//! `[kind: u8][length: u16 LE][payload]`.
//!
//! Agent to client (the agent's stdout): text lines `MICFERRY <event> [args]`.
//! Any other line is ignored, because login scripts may print to stdout.

use std::io::{self, Read, Write};

/// Bump when frames or events change incompatibly.
pub const PROTOCOL_VERSION: u32 = 1;

/// Audio on the wire: signed 16-bit little endian, mono.
pub const SAMPLE_RATE: u32 = 16_000;
/// 20 ms of audio.
pub const FRAME_SAMPLES: usize = 320;

const KIND_AUDIO: u8 = 1;
const KIND_PING: u8 = 2;
const KIND_BYE: u8 = 3;

const PREFIX: &str = "MICFERRY ";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Frame {
    /// Audio stamped with the client's clock in milliseconds. The agent uses
    /// the stamp to notice and drop sound that got stuck in the network.
    Audio { at_ms: u32, samples: Vec<i16> },
    /// Sent regularly so the agent can tell a silent client from a dead one.
    Ping,
    /// The client is leaving on purpose: clean everything up.
    Bye,
}

impl Frame {
    pub fn write_to(&self, out: &mut impl Write) -> io::Result<()> {
        let mut buf = Vec::with_capacity(8 + FRAME_SAMPLES * 2);
        match self {
            Frame::Audio { at_ms, samples } => {
                let len = u16::try_from(4 + samples.len() * 2)
                    .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "frame too long"))?;
                buf.push(KIND_AUDIO);
                buf.extend_from_slice(&len.to_le_bytes());
                buf.extend_from_slice(&at_ms.to_le_bytes());
                for s in samples {
                    buf.extend_from_slice(&s.to_le_bytes());
                }
            }
            Frame::Ping => buf.extend_from_slice(&[KIND_PING, 0, 0]),
            Frame::Bye => buf.extend_from_slice(&[KIND_BYE, 0, 0]),
        }
        out.write_all(&buf)?;
        out.flush()
    }

    /// Reads the next frame. Unknown kinds are skipped. `None` means the
    /// stream ended, also in the middle of a frame.
    pub fn read_from(input: &mut impl Read) -> io::Result<Option<Frame>> {
        loop {
            let mut head = [0u8; 3];
            if !fill(input, &mut head)? {
                return Ok(None);
            }
            let mut body = vec![0u8; usize::from(u16::from_le_bytes([head[1], head[2]]))];
            if !fill(input, &mut body)? {
                return Ok(None);
            }
            match head[0] {
                KIND_AUDIO if body.len() >= 4 => {
                    let at_ms = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);
                    let samples = body[4..]
                        .as_chunks()
                        .0
                        .iter()
                        .map(|&b| i16::from_le_bytes(b))
                        .collect();
                    return Ok(Some(Frame::Audio { at_ms, samples }));
                }
                KIND_PING => return Ok(Some(Frame::Ping)),
                KIND_BYE => return Ok(Some(Frame::Bye)),
                _ => {}
            }
        }
    }
}

fn fill(input: &mut impl Read, buf: &mut [u8]) -> io::Result<bool> {
    match input.read_exact(buf) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => Ok(false),
        Err(e) => Err(e),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// The virtual microphone is ready.
    Hello {
        protocol: u32,
        version: String,
        /// What to type instead of `claude`.
        command: String,
    },
    /// Somebody started (`true`) or stopped reading the virtual microphone.
    Listening(bool),
    /// Sent regularly so the client can tell a dead connection.
    Pong,
    /// Another device connected to this server and took over.
    Replaced,
    /// Packages that must be installed first.
    MissingPackages(Vec<String>),
    /// The agent is absent or belongs to another client version.
    NeedAgent { arch: String },
    /// Something else went wrong.
    Failed(String),
}

impl Event {
    pub fn to_line(&self) -> String {
        let body = match self {
            Event::Hello {
                protocol,
                version,
                command,
            } => format!("hello {protocol} {version} {command}"),
            Event::Listening(true) => "listening on".into(),
            Event::Listening(false) => "listening off".into(),
            Event::Pong => "pong".into(),
            Event::Replaced => "replaced".into(),
            Event::MissingPackages(p) => format!("missing-packages {}", p.join(" ")),
            Event::NeedAgent { arch } => format!("need-agent {arch}"),
            Event::Failed(why) => format!("failed {}", why.replace(['\n', '\r'], " ")),
        };
        format!("{PREFIX}{body}")
    }

    pub fn parse(line: &str) -> Option<Event> {
        let body = line.trim_end().strip_prefix(PREFIX)?;
        let (name, rest) = body.split_once(' ').unwrap_or((body, ""));
        Some(match name {
            "hello" => {
                let mut words = rest.split(' ');
                Event::Hello {
                    protocol: words.next()?.parse().ok()?,
                    version: words.next()?.into(),
                    command: words.next()?.into(),
                }
            }
            "listening" => Event::Listening(rest == "on"),
            "pong" => Event::Pong,
            "replaced" => Event::Replaced,
            "missing-packages" => {
                Event::MissingPackages(rest.split_whitespace().map(Into::into).collect())
            }
            "need-agent" => Event::NeedAgent { arch: rest.into() },
            "failed" => Event::Failed(rest.into()),
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_round_trip() {
        let frames = [
            Frame::Audio {
                at_ms: 123_456,
                samples: vec![0, -1, i16::MAX, i16::MIN],
            },
            Frame::Ping,
            Frame::Bye,
        ];
        let mut wire = Vec::new();
        for f in &frames {
            f.write_to(&mut wire).unwrap();
        }
        let mut input = wire.as_slice();
        for f in &frames {
            assert_eq!(Frame::read_from(&mut input).unwrap().as_ref(), Some(f));
        }
        assert_eq!(Frame::read_from(&mut input).unwrap(), None);
    }

    #[test]
    fn unknown_frames_are_skipped_and_truncation_is_end() {
        let mut wire = vec![99, 2, 0, 7, 7];
        Frame::Ping.write_to(&mut wire).unwrap();
        wire.extend_from_slice(&[KIND_AUDIO, 100, 0, 1]);
        let mut input = wire.as_slice();
        assert_eq!(Frame::read_from(&mut input).unwrap(), Some(Frame::Ping));
        assert_eq!(Frame::read_from(&mut input).unwrap(), None);
    }

    #[test]
    fn events_round_trip_and_noise_is_ignored() {
        for e in [
            Event::Hello {
                protocol: 1,
                version: "0.1.0".into(),
                command: "claude-voice".into(),
            },
            Event::Listening(true),
            Event::Listening(false),
            Event::Pong,
            Event::Replaced,
            Event::MissingPackages(vec!["a".into(), "b".into()]),
            Event::NeedAgent {
                arch: "x86_64".into(),
            },
            Event::Failed("no luck today".into()),
        ] {
            assert_eq!(Event::parse(&e.to_line()), Some(e));
        }
        assert_eq!(Event::parse("Welcome to Ubuntu"), None);
        assert_eq!(Event::parse("MICFERRY from-the-future 1"), None);
    }
}
