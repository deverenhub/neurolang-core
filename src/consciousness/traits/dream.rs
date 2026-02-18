/// DreamCapable — Interface for dream cycles and memory consolidation.
///
/// During dream states, the system replays and reorganizes memories.
/// The RL memory manager drives what gets consolidated, abstracted, or pruned.
///
/// Mirrors: neurolang/consciousness/interfaces/core.py::DreamEngine

/// Snapshot of a dream cycle's state.
#[derive(Debug, Clone)]
pub struct DreamState {
    pub cycle_id: u64,
    pub memories_processed: usize,
    pub memories_consolidated: usize,
    pub memories_pruned: usize,
    pub novel_patterns: usize,
    pub reward_signal: f64,
}

/// Result of a consolidation cycle.
#[derive(Debug, Clone)]
pub struct ConsolidationResult {
    pub episodes_reviewed: usize,
    pub episodes_kept: usize,
    pub episodes_deleted: usize,
    pub concepts_abstracted: usize,
    pub skills_compiled: usize,
    pub quality_score: f64,
}

/// The dream/consolidation trait.
pub trait DreamCapable {
    /// Begin a dream cycle. System must be in Drowsy or Dreaming state.
    fn begin_dream_cycle(&mut self) -> Result<u64, DreamError>;

    /// Process one batch of memories in the current dream cycle.
    fn consolidate_batch(&mut self, batch_size: usize) -> ConsolidationResult;

    /// Generate dream content — novel recombinations of memories.
    /// Used by the Diffusion backend in Phase B.
    fn generate_dream_content(&self) -> DreamState;

    /// End the dream cycle and return summary.
    fn end_dream_cycle(&mut self) -> DreamState;

    /// Check if a dream cycle is currently active.
    fn is_dreaming(&self) -> bool;
}

#[derive(Debug)]
pub enum DreamError {
    NotInDreamState,
    CycleAlreadyActive,
    NoMemoriesToProcess,
}

impl std::fmt::Display for DreamError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DreamError::NotInDreamState => write!(f, "Must be in Drowsy/Dreaming state"),
            DreamError::CycleAlreadyActive => write!(f, "Dream cycle already active"),
            DreamError::NoMemoriesToProcess => write!(f, "No memories to consolidate"),
        }
    }
}

// ── Stub ──────────────────────────────────────────────────

pub struct StubDreamEngine {
    active_cycle: Option<u64>,
    next_cycle_id: u64,
    total_processed: usize,
}

impl StubDreamEngine {
    pub fn new() -> Self {
        Self {
            active_cycle: None,
            next_cycle_id: 1,
            total_processed: 0,
        }
    }
}

impl DreamCapable for StubDreamEngine {
    fn begin_dream_cycle(&mut self) -> Result<u64, DreamError> {
        if self.active_cycle.is_some() {
            return Err(DreamError::CycleAlreadyActive);
        }
        let id = self.next_cycle_id;
        self.next_cycle_id += 1;
        self.active_cycle = Some(id);
        Ok(id)
    }

    fn consolidate_batch(&mut self, batch_size: usize) -> ConsolidationResult {
        self.total_processed += batch_size;
        // Stub: keep 80%, delete 15%, abstract 5%
        let kept = (batch_size as f64 * 0.80) as usize;
        let deleted = (batch_size as f64 * 0.15) as usize;
        let abstracted = batch_size - kept - deleted;
        ConsolidationResult {
            episodes_reviewed: batch_size,
            episodes_kept: kept,
            episodes_deleted: deleted,
            concepts_abstracted: abstracted,
            skills_compiled: 0,
            quality_score: 0.75,
        }
    }

    fn generate_dream_content(&self) -> DreamState {
        DreamState {
            cycle_id: self.active_cycle.unwrap_or(0),
            memories_processed: self.total_processed,
            memories_consolidated: (self.total_processed as f64 * 0.8) as usize,
            memories_pruned: (self.total_processed as f64 * 0.15) as usize,
            novel_patterns: 0,
            reward_signal: 0.0,
        }
    }

    fn end_dream_cycle(&mut self) -> DreamState {
        let state = self.generate_dream_content();
        self.active_cycle = None;
        self.total_processed = 0;
        state
    }

    fn is_dreaming(&self) -> bool {
        self.active_cycle.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dream_lifecycle() {
        let mut dream = StubDreamEngine::new();
        assert!(!dream.is_dreaming());

        let cycle_id = dream.begin_dream_cycle().unwrap();
        assert!(dream.is_dreaming());
        assert!(cycle_id > 0);

        let result = dream.consolidate_batch(100);
        assert_eq!(result.episodes_reviewed, 100);
        assert!(result.episodes_kept > 0);

        let state = dream.end_dream_cycle();
        assert!(!dream.is_dreaming());
        assert!(state.memories_processed > 0);
    }

    #[test]
    fn test_no_double_cycle() {
        let mut dream = StubDreamEngine::new();
        dream.begin_dream_cycle().unwrap();
        assert!(dream.begin_dream_cycle().is_err());
    }
}
