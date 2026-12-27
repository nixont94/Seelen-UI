/// Failed probes in a row tolerated while the app process is still alive. A hung app takes up to
/// `IPC_TIMEOUT` to fail each probe, so this restarts it after ~20s without a single answer.
const MAX_MISSED_PROBES: u32 = 5;

/// Tells a momentary stall of the app (busy machine, monitor being connected) from a real crash.
#[derive(Default)]
pub(super) struct MissedProbes(u32);

impl MissedProbes {
    pub(super) fn reset(&mut self) {
        self.0 = 0;
    }

    /// Registers a failed probe, returns whether the app must be restarted.
    pub(super) fn register(&mut self, process_alive: bool) -> bool {
        self.0 += 1;
        !process_alive || self.0 >= MAX_MISSED_PROBES
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_momentary_stall_does_not_restart_the_app() {
        let mut missed = MissedProbes::default();
        for _ in 0..3 {
            for _ in 1..MAX_MISSED_PROBES {
                assert!(!missed.register(true));
            }
            missed.reset();
        }
    }

    #[test]
    fn an_app_that_never_answers_is_restarted() {
        let mut missed = MissedProbes::default();
        for _ in 1..MAX_MISSED_PROBES {
            missed.register(true);
        }
        assert!(missed.register(true));
    }

    #[test]
    fn a_dead_process_is_restarted_right_away() {
        assert!(MissedProbes::default().register(false));
    }
}
