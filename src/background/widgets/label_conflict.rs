use std::time::Duration;

/// Destroying a window is asynchronous, so its label stays taken for a moment. The event loop can
/// be busy for seconds while monitors are being connected.
const MAX_ATTEMPTS: u32 = 50;
const RETRY_DELAY: Duration = Duration::from_millis(100);

/// Runs `create`, retrying while it fails because the previous window with the same label is still
/// being destroyed. Gives up early once the window is no longer wanted.
pub fn retry_on_conflict<T, E>(
    mut create: impl FnMut() -> Result<T, E>,
    is_conflict: impl Fn(&E) -> bool,
    still_wanted: impl Fn() -> bool,
    wait: impl Fn(Duration),
) -> Result<T, E> {
    let mut attempt = 1;
    loop {
        match create() {
            Err(err) if attempt < MAX_ATTEMPTS && is_conflict(&err) && still_wanted() => {
                attempt += 1;
                wait(RETRY_DELAY);
            }
            result => return result,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    fn run(failures: u32, conflict: bool, wanted: bool) -> (Result<(), ()>, u32) {
        let calls = Cell::new(0);
        let result = retry_on_conflict(
            || {
                calls.set(calls.get() + 1);
                if calls.get() > failures {
                    Ok(())
                } else {
                    Err(())
                }
            },
            |_| conflict,
            || wanted,
            |_| {},
        );
        (result, calls.get())
    }

    #[test]
    fn waits_for_the_previous_window_to_release_the_label() {
        assert_eq!(run(3, true, true), (Ok(()), 4));
    }

    #[test]
    fn gives_up_when_the_label_is_never_released() {
        assert_eq!(run(u32::MAX, true, true), (Err(()), MAX_ATTEMPTS));
    }

    #[test]
    fn other_errors_are_not_retried() {
        assert_eq!(run(3, false, true), (Err(()), 1));
    }

    #[test]
    fn stops_when_the_window_is_no_longer_wanted() {
        assert_eq!(run(3, true, false), (Err(()), 1));
    }
}
