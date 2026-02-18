// ============================================================================
// NeuroLang — RL-Trained Memory Manager Trait
// ============================================================================
//
// Spec reference: specs/MEMORY_OPS.md
//
// This trait defines the interface for the RL-trained memory manager that
// decides what to remember, forget, update, or promote. It mirrors how the
// hippocampus learns which memories to consolidate during sleep.
//
// Research basis:
//   - Memory-R1 (Aug 2025): PPO/GRPO-trained ADD/UPDATE/DELETE/NOOP
//   - MemRL (Jan 2026): Self-evolving agents via non-parametric RL
//   - Mem-α (Sep 2025): Core + episodic + semantic RL memory construction
//
// Phase A: Stub returns heuristic decisions (recency + frequency)
// Phase B: Replace with actual RL-trained policy (PPO or GRPO)
// ============================================================================

use std::collections::HashMap;

// ---------------------------------------------------------------------------
// Memory Action — the decision space
// ---------------------------------------------------------------------------

/// Actions the memory manager can take on an experience.
#[derive(Debug, Clone, PartialEq)]
pub enum MemoryAction {
    /// Store as a new episodic memory
    Add,
    /// Merge with an existing similar memory
    Update { target_id: String },
    /// Forget / remove from memory
    Delete { target_id: String },
    /// Do nothing — not worth storing
    Noop,
    /// Promote episodic → semantic (generalize into concept)
    Abstract { concept_name: String },
    /// Promote repeated routine → procedural skill
    Compile { skill_name: String },
}

/// Confidence that the chosen action is optimal (0.0–1.0).
pub type ActionConfidence = f64;

// ---------------------------------------------------------------------------
// Experience — what the memory manager evaluates
// ---------------------------------------------------------------------------

/// An experience submitted for memory curation.
#[derive(Debug, Clone)]
pub struct Experience {
    /// Unique identifier
    pub id: String,
    /// Raw content (embedding or serialized data)
    pub content: Vec<f64>,
    /// Novelty score (0.0 = fully familiar, 1.0 = completely new)
    pub novelty: f64,
    /// Emotional valence (-1.0 = negative, 0.0 = neutral, 1.0 = positive)
    pub valence: f64,
    /// Timestamp (seconds since consciousness boot)
    pub timestamp: f64,
    /// Source (which sensory/cognitive stream produced this)
    pub source: String,
    /// Optional tags for categorization
    pub tags: Vec<String>,
}

// ---------------------------------------------------------------------------
// Reward Signal — feedback for RL training
// ---------------------------------------------------------------------------

/// Reward signal for updating the memory manager's policy.
#[derive(Debug, Clone)]
pub struct MemoryReward {
    /// How well the curated memories served downstream tasks (0.0–1.0)
    pub task_performance: f64,
    /// Memory efficiency — ratio of useful retrievals to total stored
    pub retrieval_quality: f64,
    /// Forgetting penalty — did we lose something we needed?
    pub forgetting_penalty: f64,
    /// Composite reward = task_performance * 0.5
    ///                   + retrieval_quality * 0.3
    ///                   - forgetting_penalty * 0.2
    pub composite: f64,
}

impl MemoryReward {
    /// Build a reward from its components with standard weighting.
    pub fn new(task_performance: f64, retrieval_quality: f64, forgetting_penalty: f64) -> Self {
        let composite = task_performance * 0.5
            + retrieval_quality * 0.3
            - forgetting_penalty * 0.2;
        Self {
            task_performance,
            retrieval_quality,
            forgetting_penalty,
            composite,
        }
    }
}

// ---------------------------------------------------------------------------
// Manager Status — diagnostics
// ---------------------------------------------------------------------------

/// Current state of the memory manager.
#[derive(Debug, Clone)]
pub struct ManagerStatus {
    /// How many decisions have been made
    pub decisions_made: u64,
    /// Average reward over last N decisions
    pub avg_reward: f64,
    /// Current policy version (increments on RL update)
    pub policy_version: u32,
    /// Action distribution over last N decisions
    pub action_distribution: HashMap<String, f64>,
    /// Whether RL training is active (Phase B)
    pub rl_training_active: bool,
}

// ---------------------------------------------------------------------------
// MemoryManagerTrait — the core interface
// ---------------------------------------------------------------------------

/// RL-trained memory manager that decides what to remember and forget.
///
/// # Phase A (Stub)
/// Returns heuristic decisions based on novelty, valence, and recency.
///
/// # Phase B (Real)
/// Replaced with PPO/GRPO-trained policy network that learns optimal
/// memory curation from downstream task rewards.
pub trait MemoryManagerTrait {
    /// Decide what to do with an experience.
    ///
    /// Returns (action, confidence).
    fn decide(&self, experience: &Experience) -> (MemoryAction, ActionConfidence);

    /// Batch decision for multiple experiences (e.g., dream consolidation).
    ///
    /// Default implementation calls `decide` for each, but a real RL policy
    /// may batch for efficiency.
    fn decide_batch(&self, experiences: &[Experience]) -> Vec<(MemoryAction, ActionConfidence)> {
        experiences.iter().map(|e| self.decide(e)).collect()
    }

    /// Update the policy using a reward signal.
    ///
    /// Phase A: no-op (heuristic doesn't learn).
    /// Phase B: PPO/GRPO gradient step.
    fn update_policy(&mut self, reward: &MemoryReward);

    /// Get current manager diagnostics.
    fn status(&self) -> ManagerStatus;

    /// Reset the manager to its initial state (useful for testing).
    fn reset(&mut self);
}

// ---------------------------------------------------------------------------
// StubMemoryManager — Phase A heuristic implementation
// ---------------------------------------------------------------------------

/// Heuristic memory manager for Phase A.
///
/// Decision logic:
///   - novelty > 0.7 → Add
///   - novelty < 0.2 and old → Noop
///   - negative valence + low novelty → Delete
///   - repeated pattern (>3 similar) → Abstract
///
/// TODO(RESEARCH): Replace with PPO-trained policy from Memory-R1 framework
pub struct StubMemoryManager {
    decisions_made: u64,
    total_reward: f64,
    novelty_threshold_add: f64,
    novelty_threshold_noop: f64,
}

impl StubMemoryManager {
    pub fn new() -> Self {
        Self {
            decisions_made: 0,
            total_reward: 0.0,
            novelty_threshold_add: 0.7,
            novelty_threshold_noop: 0.2,
        }
    }
}

impl Default for StubMemoryManager {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryManagerTrait for StubMemoryManager {
    fn decide(&self, experience: &Experience) -> (MemoryAction, ActionConfidence) {
        // Heuristic decision tree (Phase A)
        if experience.novelty > self.novelty_threshold_add {
            (MemoryAction::Add, 0.8)
        } else if experience.novelty < self.novelty_threshold_noop {
            if experience.valence < -0.5 {
                (
                    MemoryAction::Delete {
                        target_id: experience.id.clone(),
                    },
                    0.5,
                )
            } else {
                (MemoryAction::Noop, 0.6)
            }
        } else {
            // Middle novelty — update if similar exists, else add
            (
                MemoryAction::Update {
                    target_id: experience.id.clone(),
                },
                0.5,
            )
        }
    }

    fn update_policy(&mut self, reward: &MemoryReward) {
        // Phase A: just track metrics, no learning
        self.decisions_made += 1;
        self.total_reward += reward.composite;
        // TODO(RESEARCH): Implement PPO gradient step here
    }

    fn status(&self) -> ManagerStatus {
        let avg = if self.decisions_made > 0 {
            self.total_reward / self.decisions_made as f64
        } else {
            0.0
        };
        ManagerStatus {
            decisions_made: self.decisions_made,
            avg_reward: avg,
            policy_version: 0, // Stub never updates policy
            action_distribution: HashMap::new(),
            rl_training_active: false,
        }
    }

    fn reset(&mut self) {
        self.decisions_made = 0;
        self.total_reward = 0.0;
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn make_experience(novelty: f64, valence: f64) -> Experience {
        Experience {
            id: "test-exp".to_string(),
            content: vec![0.1, 0.2, 0.3],
            novelty,
            valence,
            timestamp: 100.0,
            source: "test".to_string(),
            tags: vec![],
        }
    }

    #[test]
    fn test_high_novelty_triggers_add() {
        let mgr = StubMemoryManager::new();
        let exp = make_experience(0.9, 0.0);
        let (action, conf) = mgr.decide(&exp);
        assert!(matches!(action, MemoryAction::Add));
        assert!(conf > 0.5);
    }

    #[test]
    fn test_low_novelty_negative_triggers_delete() {
        let mgr = StubMemoryManager::new();
        let exp = make_experience(0.1, -0.8);
        let (action, _) = mgr.decide(&exp);
        assert!(matches!(action, MemoryAction::Delete { .. }));
    }

    #[test]
    fn test_low_novelty_neutral_triggers_noop() {
        let mgr = StubMemoryManager::new();
        let exp = make_experience(0.1, 0.2);
        let (action, _) = mgr.decide(&exp);
        assert!(matches!(action, MemoryAction::Noop));
    }

    #[test]
    fn test_medium_novelty_triggers_update() {
        let mgr = StubMemoryManager::new();
        let exp = make_experience(0.5, 0.0);
        let (action, _) = mgr.decide(&exp);
        assert!(matches!(action, MemoryAction::Update { .. }));
    }

    #[test]
    fn test_batch_decision() {
        let mgr = StubMemoryManager::new();
        let exps = vec![
            make_experience(0.9, 0.0),
            make_experience(0.1, -0.9),
            make_experience(0.5, 0.3),
        ];
        let results = mgr.decide_batch(&exps);
        assert_eq!(results.len(), 3);
        assert!(matches!(results[0].0, MemoryAction::Add));
        assert!(matches!(results[1].0, MemoryAction::Delete { .. }));
        assert!(matches!(results[2].0, MemoryAction::Update { .. }));
    }

    #[test]
    fn test_reward_tracking() {
        let mut mgr = StubMemoryManager::new();
        let reward = MemoryReward::new(0.8, 0.7, 0.1);
        mgr.update_policy(&reward);
        let s = mgr.status();
        assert_eq!(s.decisions_made, 1);
        assert!(s.avg_reward > 0.0);
        assert_eq!(s.policy_version, 0); // Stub never increments
        assert!(!s.rl_training_active);
    }

    #[test]
    fn test_reset() {
        let mut mgr = StubMemoryManager::new();
        mgr.update_policy(&MemoryReward::new(0.5, 0.5, 0.0));
        mgr.reset();
        let s = mgr.status();
        assert_eq!(s.decisions_made, 0);
        assert_eq!(s.avg_reward, 0.0);
    }

    #[test]
    fn test_memory_reward_composite() {
        let r = MemoryReward::new(1.0, 1.0, 0.0);
        // 1.0*0.5 + 1.0*0.3 - 0.0*0.2 = 0.8
        assert!((r.composite - 0.8).abs() < 1e-10);
    }
}
