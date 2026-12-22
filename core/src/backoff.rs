//! Pauses between reconnection attempts.

use std::time::Duration;

const STEPS: [u64; 5] = [1, 2, 5, 10, 30];

#[derive(Debug, Default)]
pub struct Backoff {
    step: usize,
}

impl Backoff {
    /// The pause before the next attempt: 1, 2, 5, 10, then always 30 seconds.
    pub fn next_delay(&mut self) -> Duration {
        let secs = STEPS[self.step.min(STEPS.len() - 1)];
        self.step += 1;
        Duration::from_secs(secs)
    }

    /// Call after a successful connection.
    pub fn reset(&mut self) {
        self.step = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_schedule_and_resets() {
        let mut b = Backoff::default();
        let secs: Vec<u64> = (0..7).map(|_| b.next_delay().as_secs()).collect();
        assert_eq!(secs, [1, 2, 5, 10, 30, 30, 30]);
        b.reset();
        assert_eq!(b.next_delay().as_secs(), 1);
    }
}
