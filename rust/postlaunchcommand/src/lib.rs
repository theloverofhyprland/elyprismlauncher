// SPDX-License-Identifier: GPL-3.0-only

//! Port of the state-handling half of
//! `launcher/launch/steps/PostLaunchCommand.cpp` (`on_state`, `abort`).
//!
//! Process spawning/log plumbing stays in C++; this crate maps a
//! `LoggedProcess::State` + exit code to the step outcome, verbatim messages
//! included.

/// Mirrors `LoggedProcess::State` (the values the switch cares about plus the
/// running states `abort()` checks).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessState {
    NotRunning,
    Starting,
    Running,
    Finished,
    Crashed,
    Aborted,
    FailedToStart,
}

/// What `on_state` would emit.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// `emitFailed(error)` with the exact C++ message text.
    Failed(String),
    /// `emitSucceeded()` — "Post-Launch command ran successfully."
    Succeeded,
    /// States the switch ignores (`default: break;`).
    Ignored,
}

/// Mirrors `void PostLaunchCommand::on_state(LoggedProcess::State state)`.
pub fn on_state(state: ProcessState, exit_code: i32) -> Outcome {
    let get_error = || format!("Post-Launch command failed with code {exit_code}.\n\n");
    match state {
        ProcessState::Aborted | ProcessState::Crashed | ProcessState::FailedToStart => {
            Outcome::Failed(get_error())
        }
        ProcessState::Finished => {
            if exit_code != 0 {
                Outcome::Failed(get_error())
            } else {
                Outcome::Succeeded
            }
        }
        // default: break;
        _ => Outcome::Ignored,
    }
}

/// Mirrors `bool PostLaunchCommand::abort()` — kill only while the process is
/// starting or running; the return value is always true, as in C++.
pub fn should_kill_on_abort(state: ProcessState) -> bool {
    matches!(state, ProcessState::Running | ProcessState::Starting)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crash_family_fails() {
        for s in [ProcessState::Aborted, ProcessState::Crashed, ProcessState::FailedToStart] {
            assert_eq!(
                on_state(s, 3),
                Outcome::Failed("Post-Launch command failed with code 3.\n\n".into())
            );
        }
    }

    #[test]
    fn nonzero_exit_fails() {
        assert_eq!(
            on_state(ProcessState::Finished, 1),
            Outcome::Failed("Post-Launch command failed with code 1.\n\n".into())
        );
    }

    #[test]
    fn zero_exit_succeeds() {
        assert_eq!(on_state(ProcessState::Finished, 0), Outcome::Succeeded);
    }

    #[test]
    fn running_states_are_ignored_by_the_switch_but_killed_on_abort() {
        assert_eq!(on_state(ProcessState::Running, 0), Outcome::Ignored);
        assert_eq!(on_state(ProcessState::Starting, 0), Outcome::Ignored);
        assert!(should_kill_on_abort(ProcessState::Running));
        assert!(should_kill_on_abort(ProcessState::Starting));
        assert!(!should_kill_on_abort(ProcessState::Finished));
    }
}
