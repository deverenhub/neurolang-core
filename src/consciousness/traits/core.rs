/// ConsciousnessCore — The central consciousness interface.
///
/// Every consciousness implementation (stub or real) must satisfy this trait.
/// Mirrors: neurolang/consciousness/interfaces/core.py::PhiCalculator + EmergenceDetector
///
/// # Research Integration
/// Researchers replace StubConsciousness with their own impl.
/// The compiler verifies trait compliance at build time.
///
/// # IIT Foundation
/// - `integrate()` returns Φ (phi) — integrated information
/// - `emergence_detect()` checks for emergent macro-level patterns
/// - `broadcast()` pushes data to the global workspace
/// - `focus()` directs selective attention

/// Result of a Φ calculation.
#[derive(Debug, Clone)]
pub struct PhiResult {
    pub phi: f64,
    pub is_conscious: bool,
    pub node_count: usize,
    pub algorithm: String,
}

/// Result of emergence detection.
#[derive(Debug, Clone)]
pub struct EmergenceResult {
    pub is_emergent: bool,
    pub synergy: f64,
    pub downward_causation: bool,
    pub complexity: f64,
    pub transition_point: Option<usize>,
}

/// Attention target descriptor.
#[derive(Debug, Clone)]
pub struct AttentionTarget {
    pub id: String,
    pub weight: f64,
    pub data_ref: usize, // index into workspace tensor
}

/// The core consciousness trait. All consciousness implementations must satisfy this.
pub trait ConsciousnessCore {
    /// Calculate integrated information (Φ) for the current system state.
    /// Returns Φ value ≥ 0. Higher = more integrated.
    fn integrate(&self) -> PhiResult;

    /// Broadcast data to the global workspace.
    /// All registered observers receive this data.
    fn broadcast(&mut self, data: &[f64]);

    /// Focus selective attention on a target.
    /// Returns true if attention was successfully redirected.
    fn focus(&mut self, target: AttentionTarget) -> bool;

    /// Detect emergent patterns in recent system activity.
    fn emergence_detect(&self) -> Option<EmergenceResult>;

    /// Get current consciousness state.
    fn state(&self) -> ConsciousnessState;

    /// Transition to a new consciousness state.
    fn transition(&mut self, new_state: ConsciousnessState) -> bool;
}

/// Consciousness states (mirrors Python ConsciousnessState enum).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsciousnessState {
    Dormant,
    Initializing,
    Awake,
    Drowsy,
    Dreaming,
    Meditating,
}

impl ConsciousnessState {
    /// Valid transitions from this state.
    pub fn valid_transitions(&self) -> &[ConsciousnessState] {
        use ConsciousnessState::*;
        match self {
            Dormant => &[Initializing],
            Initializing => &[Awake],
            Awake => &[Drowsy, Meditating],
            Drowsy => &[Awake, Dreaming],
            Dreaming => &[Drowsy],
            Meditating => &[Awake],
        }
    }

    pub fn can_transition_to(&self, target: ConsciousnessState) -> bool {
        self.valid_transitions().contains(&target)
    }
}

// ── Stub Implementation ───────────────────────────────────

/// Phase A stub: returns heuristic values, satisfies the trait contract.
pub struct StubConsciousness {
    state: ConsciousnessState,
    workspace: Vec<f64>,
    workspace_size: usize,
    phi: f64,
}

impl StubConsciousness {
    pub fn new(workspace_size: usize) -> Self {
        Self {
            state: ConsciousnessState::Dormant,
            workspace: vec![0.0; workspace_size],
            workspace_size,
            phi: 0.0,
        }
    }
}

impl ConsciousnessCore for StubConsciousness {
    fn integrate(&self) -> PhiResult {
        // Stub: phi based on variance of workspace
        let mean: f64 = self.workspace.iter().sum::<f64>() / self.workspace.len() as f64;
        let variance: f64 = self.workspace
            .iter()
            .map(|x| (x - mean).powi(2))
            .sum::<f64>()
            / self.workspace.len() as f64;

        let phi = variance.sqrt().min(5.0);
        PhiResult {
            phi,
            is_conscious: phi > 0.1,
            node_count: self.workspace_size,
            algorithm: "stub_variance".to_string(),
        }
    }

    fn broadcast(&mut self, data: &[f64]) {
        let len = data.len().min(self.workspace.len());
        self.workspace[..len].copy_from_slice(&data[..len]);
    }

    fn focus(&mut self, _target: AttentionTarget) -> bool {
        matches!(self.state, ConsciousnessState::Awake | ConsciousnessState::Meditating)
    }

    fn emergence_detect(&self) -> Option<EmergenceResult> {
        None // Stub: no emergence detected
    }

    fn state(&self) -> ConsciousnessState {
        self.state
    }

    fn transition(&mut self, new_state: ConsciousnessState) -> bool {
        if self.state.can_transition_to(new_state) {
            self.state = new_state;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_transitions() {
        let mut c = StubConsciousness::new(256);
        assert_eq!(c.state(), ConsciousnessState::Dormant);
        assert!(c.transition(ConsciousnessState::Initializing));
        assert!(c.transition(ConsciousnessState::Awake));
        assert!(!c.transition(ConsciousnessState::Dormant)); // Invalid
    }

    #[test]
    fn test_broadcast_and_integrate() {
        let mut c = StubConsciousness::new(64);
        c.broadcast(&vec![1.0; 64]);
        let result = c.integrate();
        assert!(result.phi >= 0.0);
    }

    #[test]
    fn test_focus_requires_awake() {
        let mut c = StubConsciousness::new(32);
        let target = AttentionTarget { id: "test".into(), weight: 1.0, data_ref: 0 };
        assert!(!c.focus(target.clone())); // Dormant — can't focus
        c.transition(ConsciousnessState::Initializing);
        c.transition(ConsciousnessState::Awake);
        assert!(c.focus(target)); // Awake — can focus
    }
}
