//! Outgoing frames. On a slow network old sound is dropped, never piled up.

use crate::protocol::Frame;
use std::collections::VecDeque;
use std::sync::{Condvar, Mutex};

/// One second of 20 ms frames.
const MAX_AUDIO_FRAMES: usize = 50;

#[derive(Default)]
struct State {
    frames: VecDeque<Frame>,
    audio: usize,
    closed: bool,
}

#[derive(Default)]
pub struct FrameQueue {
    state: Mutex<State>,
    ready: Condvar,
}

impl FrameQueue {
    pub fn push(&self, frame: Frame) {
        let mut s = self.state.lock().unwrap();
        if s.closed {
            return;
        }
        if matches!(frame, Frame::Audio { .. }) {
            if s.audio >= MAX_AUDIO_FRAMES
                && let Some(oldest) = s
                    .frames
                    .iter()
                    .position(|f| matches!(f, Frame::Audio { .. }))
            {
                s.frames.remove(oldest);
                s.audio -= 1;
            }
            s.audio += 1;
        } else if frame == Frame::Ping && s.frames.contains(&Frame::Ping) {
            return;
        }
        s.frames.push_back(frame);
        self.ready.notify_one();
    }

    /// Waits for the next frame. `None` after `close` once all is sent.
    pub fn pop(&self) -> Option<Frame> {
        let mut s = self.state.lock().unwrap();
        loop {
            if let Some(f) = s.frames.pop_front() {
                if matches!(f, Frame::Audio { .. }) {
                    s.audio -= 1;
                }
                return Some(f);
            }
            if s.closed {
                return None;
            }
            s = self.ready.wait(s).unwrap();
        }
    }

    pub fn close(&self) {
        self.state.lock().unwrap().closed = true;
        self.ready.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn audio(at_ms: u32) -> Frame {
        Frame::Audio {
            at_ms,
            samples: vec![],
        }
    }

    #[test]
    fn drops_the_oldest_audio_but_keeps_control_frames() {
        let q = FrameQueue::default();
        q.push(Frame::Ping);
        for i in 0..60 {
            q.push(audio(i));
        }
        q.push(Frame::Bye);
        q.close();
        let got: Vec<Frame> = std::iter::from_fn(|| q.pop()).collect();
        assert_eq!(got.len(), 52);
        assert_eq!(got[0], Frame::Ping);
        assert_eq!(got[1], audio(10));
        assert_eq!(got[50], audio(59));
        assert_eq!(got[51], Frame::Bye);
    }

    #[test]
    fn pings_do_not_pile_up() {
        let q = FrameQueue::default();
        q.push(Frame::Ping);
        q.push(Frame::Ping);
        q.close();
        assert_eq!(q.pop(), Some(Frame::Ping));
        assert_eq!(q.pop(), None);
    }
}
