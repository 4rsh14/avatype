//! Formal dictation state machine (A15).
//!
//! Shells historically tracked dictation with loose boolean flags
//! (dictating/stop/cancel), which permits impossible combinations
//! (stop-after-cancel, start-while-transcribing, double-finish) that
//! each shell then has to defend against ad hoc. This machine is the
//! single definition of legal lifecycle transitions; shells feed it
//! events at their boundaries and treat an invalid transition as a
//! bug to log, not a state to improvise around.
//!
//! ```text
//! Idle --Start--> Recording --Stop--> Transcribing --Transcribed--> Inserting
//!  ^                |  \                  |                            |
//!  |                |   Cancel            | Cancel/Fail                | Inserted
//!  +----Reset---- Cancelled/Failed/Done <-+----------------------------+
//! ```
//! Fail is legal from Recording/Transcribing/Inserting. Start is
//! legal from Idle and from any terminal state (Done/Failed/
//! Cancelled) so a shell need not Reset between dictations.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DictationState {
    Idle,
    Recording,
    Transcribing,
    Inserting,
    Done,
    Failed,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DictationEvent {
    Start,
    Stop,
    Cancel,
    Transcribed,
    Inserted,
    Fail,
    Reset,
}

impl DictationState {
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            DictationState::Done | DictationState::Failed | DictationState::Cancelled
        )
    }
    pub fn is_active(self) -> bool {
        matches!(
            self,
            DictationState::Recording | DictationState::Transcribing | DictationState::Inserting
        )
    }
    pub fn as_str(self) -> &'static str {
        match self {
            DictationState::Idle => "idle",
            DictationState::Recording => "recording",
            DictationState::Transcribing => "transcribing",
            DictationState::Inserting => "inserting",
            DictationState::Done => "done",
            DictationState::Failed => "failed",
            DictationState::Cancelled => "cancelled",
        }
    }
}

/// The transition table. `Err` describes the illegal (state, event)
/// pair; state is unchanged on error.
pub fn transition(state: DictationState, event: DictationEvent) -> Result<DictationState, String> {
    use DictationEvent as E;
    use DictationState as S;
    let next = match (state, event) {
        (S::Idle, E::Start) => S::Recording,
        (s, E::Start) if s.is_terminal() => S::Recording,
        (S::Recording, E::Stop) => S::Transcribing,
        (S::Recording | S::Transcribing, E::Cancel) => S::Cancelled,
        (S::Transcribing, E::Transcribed) => S::Inserting,
        (S::Inserting, E::Inserted) => S::Done,
        (S::Recording | S::Transcribing | S::Inserting, E::Fail) => S::Failed,
        (s, E::Reset) if s.is_terminal() || s == S::Idle => S::Idle,
        _ => {
            return Err(format!(
                "invalid dictation transition: {} + {:?}",
                state.as_str(),
                event
            ))
        }
    };
    Ok(next)
}

/// Stateful wrapper shells hold onto.
#[derive(Clone, Debug)]
pub struct DictationMachine {
    state: DictationState,
}

impl Default for DictationMachine {
    fn default() -> Self {
        Self::new()
    }
}

impl DictationMachine {
    pub fn new() -> Self {
        Self {
            state: DictationState::Idle,
        }
    }
    pub fn state(&self) -> DictationState {
        self.state
    }
    pub fn apply(&mut self, event: DictationEvent) -> Result<DictationState, String> {
        self.state = transition(self.state, event)?;
        Ok(self.state)
    }
    /// Apply, logging instead of failing: for shell boundaries where
    /// the legacy flags still drive behaviour and an invalid
    /// transition must be visible but not fatal.
    pub fn apply_logged(&mut self, event: DictationEvent) -> DictationState {
        match self.apply(event) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("avatype: {e}");
                self.state
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use DictationEvent as E;
    use DictationState as S;

    #[test]
    fn happy_path_and_restart() {
        let mut m = DictationMachine::new();
        assert_eq!(m.apply(E::Start).unwrap(), S::Recording);
        assert_eq!(m.apply(E::Stop).unwrap(), S::Transcribing);
        assert_eq!(m.apply(E::Transcribed).unwrap(), S::Inserting);
        assert_eq!(m.apply(E::Inserted).unwrap(), S::Done);
        // Restart directly from terminal, and via Reset.
        assert_eq!(m.apply(E::Start).unwrap(), S::Recording);
        assert_eq!(m.apply(E::Cancel).unwrap(), S::Cancelled);
        assert_eq!(m.apply(E::Reset).unwrap(), S::Idle);
    }

    #[test]
    fn invalid_transitions_rejected_state_unchanged() {
        let mut m = DictationMachine::new();
        for ev in [E::Stop, E::Cancel, E::Transcribed, E::Inserted, E::Fail] {
            assert!(m.apply(ev).is_err(), "{ev:?} from idle");
            assert_eq!(m.state(), S::Idle);
        }
        m.apply(E::Start).unwrap();
        // Double start, insert before transcribe: illegal.
        assert!(m.apply(E::Start).is_err());
        assert!(m.apply(E::Inserted).is_err());
        assert_eq!(m.state(), S::Recording);
        // Fail from any active state; then no Stop after failure.
        assert_eq!(m.apply(E::Fail).unwrap(), S::Failed);
        assert!(m.apply(E::Stop).is_err());
        assert!(m.apply(E::Cancel).is_err());
    }

    #[test]
    fn cancel_paths() {
        for stop_first in [false, true] {
            let mut m = DictationMachine::new();
            m.apply(E::Start).unwrap();
            if stop_first {
                m.apply(E::Stop).unwrap();
            }
            assert_eq!(m.apply(E::Cancel).unwrap(), S::Cancelled);
        }
        // Too late to cancel once inserting (text may already land).
        let mut m = DictationMachine::new();
        m.apply(E::Start).unwrap();
        m.apply(E::Stop).unwrap();
        m.apply(E::Transcribed).unwrap();
        assert!(m.apply(E::Cancel).is_err());
    }
}
