//! Fixed-timestep accumulator: wall time in, whole simulation ticks out.
//!
//! The classic game-loop split: render as often as the UI likes, but
//! advance the simulation in FIXED steps so movement speed never
//! depends on frame rate. The app owns the clock and the loop (an
//! `abstracttui::reactive::after` timer chain, as in the `viewer3d`
//! example); the `Ticker` just converts elapsed time into a whole
//! number of due steps.
//!
//! ```
//! use std::time::{Duration, Instant};
//! use abstracttui_iso::Ticker;
//!
//! let mut ticker = Ticker::new(Duration::from_millis(100));
//! let t0 = Instant::now();
//! assert_eq!(ticker.advance(t0), 0); // first call arms the clock
//! assert_eq!(ticker.advance(t0 + Duration::from_millis(250)), 2);
//! assert_eq!(ticker.advance(t0 + Duration::from_millis(300)), 1);
//! ```

use std::time::{Duration, Instant};

/// Converts elapsed wall time into due fixed steps, carrying the
/// remainder. See the [module docs](self) for the loop shape.
#[derive(Clone, Debug)]
pub struct Ticker {
    step: Duration,
    acc: Duration,
    last: Option<Instant>,
    catch_up_cap: u32,
}

impl Ticker {
    /// A ticker stepping every `step` (zero steps are treated as 1 ns
    /// so the math stays finite). The catch-up cap defaults to 8.
    pub fn new(step: Duration) -> Ticker {
        Ticker {
            step: step.max(Duration::from_nanos(1)),
            acc: Duration::ZERO,
            last: None,
            catch_up_cap: 8,
        }
    }

    /// How many steps one `advance` may report at most. A stall longer
    /// than `cap * step` (the app was suspended, the terminal was
    /// blocked) DROPS the excess instead of replaying it — the
    /// spiral-of-death guard: simulating a minute of backlog in one
    /// frame would stall the next frame too. Minimum 1.
    pub fn catch_up_cap(mut self, cap: u32) -> Ticker {
        self.catch_up_cap = cap.max(1);
        self
    }

    /// The fixed step this ticker counts in.
    pub fn step(&self) -> Duration {
        self.step
    }

    /// Account wall time up to `now`; returns how many fixed steps are
    /// due (0 or more — run your simulation that many times). The first
    /// call arms the clock and returns 0; a `now` earlier than the last
    /// one (clocks handed in out of order) counts as no elapsed time —
    /// and does NOT move the clock backwards, so the interval it would
    /// rewind over is never counted twice.
    pub fn advance(&mut self, now: Instant) -> u32 {
        let Some(last) = self.last else {
            self.last = Some(now);
            return 0;
        };
        if now <= last {
            return 0;
        }
        self.last = Some(now);
        self.acc += now.saturating_duration_since(last);
        let due = (self.acc.as_nanos() / self.step.as_nanos()) as u64;
        if due as u32 > self.catch_up_cap || due > u64::from(u32::MAX) {
            // Too far behind: drop the backlog, stay real-time.
            self.acc = Duration::ZERO;
            return self.catch_up_cap;
        }
        self.acc -= self.step * due as u32;
        due as u32
    }

    /// Forget the armed clock and backlog: call when resuming after a
    /// deliberate pause so the pause is not simulated.
    pub fn reset(&mut self) {
        self.acc = Duration::ZERO;
        self.last = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remainders_carry_between_calls() {
        let mut t = Ticker::new(Duration::from_millis(10));
        let t0 = Instant::now();
        assert_eq!(t.advance(t0), 0);
        assert_eq!(t.advance(t0 + Duration::from_millis(25)), 2);
        // 5 ms carried; 5 more completes one step.
        assert_eq!(t.advance(t0 + Duration::from_millis(30)), 1);
        assert_eq!(t.advance(t0 + Duration::from_millis(30)), 0);
    }

    #[test]
    fn a_long_stall_is_capped_and_the_backlog_dropped() {
        let mut t = Ticker::new(Duration::from_millis(10)).catch_up_cap(3);
        let t0 = Instant::now();
        t.advance(t0);
        assert_eq!(t.advance(t0 + Duration::from_secs(60)), 3);
        // The backlog is gone: the next short interval owes little.
        assert_eq!(
            t.advance(t0 + Duration::from_secs(60) + Duration::from_millis(10)),
            1
        );
    }

    #[test]
    fn time_never_runs_backwards_and_reset_rearms() {
        let mut t = Ticker::new(Duration::from_millis(10));
        let t0 = Instant::now();
        t.advance(t0 + Duration::from_secs(1));
        assert_eq!(t.advance(t0), 0, "earlier clock = no elapsed time");
        // ...and the clock did not rewind: returning to the already-
        // counted instant owes nothing (the adversarial-review nit —
        // storing the earlier clock would re-count the gap).
        assert_eq!(t.advance(t0 + Duration::from_secs(1)), 0, "no recount");
        t.reset();
        assert_eq!(t.advance(t0 + Duration::from_secs(5)), 0, "rearmed");
        assert_eq!(
            t.advance(t0 + Duration::from_secs(5) + Duration::from_millis(20)),
            2
        );
    }

    #[test]
    fn zero_steps_are_made_finite() {
        let mut t = Ticker::new(Duration::ZERO);
        let t0 = Instant::now();
        t.advance(t0);
        // One nanosecond step, capped at the default 8.
        assert_eq!(t.advance(t0 + Duration::from_secs(1)), 8);
    }
}
