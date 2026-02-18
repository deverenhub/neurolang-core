/// Memory Traits — Working, Episodic, Semantic, Procedural + RL Manager
///
/// Mirrors: neurolang/memory/{working,episodic,semantic,procedural}
///          neurolang/memory/interfaces/manager.py
///
/// The RL MemoryManager decides what to ADD/UPDATE/DELETE/NOOP/ABSTRACT/COMPILE
/// across all memory systems. It receives reward signals based on downstream
/// task performance (Memory-R1 / MemRL paradigm).

/// Actions the RL memory manager can take.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryAction {
    Add,
    Update,
    Delete,
    Noop,
    Abstract, // Promote episode → semantic concept
    Compile,  // Promote routine → procedural skill
}

/// A timestamped memory episode.
#[derive(Debug, Clone)]
pub struct Episode {
    pub id: u64,
    pub data: Vec<f64>,
    pub timestamp: f64,
    pub importance: f64,
    pub access_count: u32,
    pub tags: Vec<String>,
}

/// A concept in the semantic graph.
#[derive(Debug, Clone)]
pub struct Concept {
    pub name: String,
    pub embedding: Vec<f64>,
    pub weight: f64,
    pub relations: Vec<(String, String)>, // (target_name, relation_type)
}

/// A compiled skill.
#[derive(Debug, Clone)]
pub struct Skill {
    pub name: String,
    pub description: String,
    pub invocation_count: u64,
}

// ── Trait: WorkingMemory ──────────────────────────────────

pub trait WorkingMemoryTrait {
    /// Push an item. If at capacity, oldest is evicted.
    fn push(&mut self, data: Vec<f64>) -> bool;

    /// Get all items currently in working memory.
    fn contents(&self) -> &[Vec<f64>];

    /// Number of items currently held.
    fn len(&self) -> usize;

    /// Maximum capacity (7±2).
    fn capacity(&self) -> usize;

    /// Clear working memory.
    fn clear(&mut self);
}

// ── Trait: EpisodicMemory ─────────────────────────────────

pub trait EpisodicMemoryTrait {
    /// Store a new episode.
    fn store(&mut self, episode: Episode);

    /// Recall episodes similar to query vector. Returns top k.
    fn recall(&self, query: &[f64], k: usize) -> Vec<Episode>;

    /// Get recent episodes within a time window.
    fn recent(&self, hours: f64) -> Vec<Episode>;

    /// Forget (delete) an episode by ID.
    fn forget(&mut self, id: u64) -> bool;

    /// Total episodes stored.
    fn count(&self) -> usize;
}

// ── Trait: SemanticMemory ─────────────────────────────────

pub trait SemanticMemoryTrait {
    /// Add a concept node.
    fn add_concept(&mut self, concept: Concept);

    /// Query by embedding similarity. Returns top k.
    fn query(&self, embedding: &[f64], k: usize) -> Vec<Concept>;

    /// Add a relation between two concepts.
    fn add_relation(&mut self, source: &str, target: &str, relation: &str) -> bool;

    /// Get neighbors of a concept.
    fn neighbors(&self, name: &str) -> Vec<(String, String)>;

    /// Merge two concepts into one.
    fn merge(&mut self, name_a: &str, name_b: &str, merged_name: &str) -> bool;

    /// Remove a concept.
    fn prune(&mut self, name: &str) -> bool;

    /// Total concepts stored.
    fn concept_count(&self) -> usize;
}

// ── Trait: ProceduralMemory ───────────────────────────────

pub trait ProceduralMemoryTrait {
    /// Register a named skill.
    fn register(&mut self, skill: Skill);

    /// Look up a skill by name.
    fn get_skill(&self, name: &str) -> Option<&Skill>;

    /// Mark a skill invocation (increments counter).
    fn record_invocation(&mut self, name: &str) -> bool;

    /// Archive (remove) a skill.
    fn archive(&mut self, name: &str) -> bool;

    /// List all skills.
    fn list_skills(&self) -> Vec<&Skill>;
}

// ── Trait: RL MemoryManager ───────────────────────────────

/// The RL-trained memory manager. Decides what to remember and forget.
/// See specs/MEMORY_OPS.md for full specification.
pub trait MemoryManagerTrait {
    /// Decide what to do with an episode.
    fn decide(&self, episode: &Episode) -> MemoryAction;

    /// Update the manager with a reward signal (RL training step).
    fn update(&mut self, reward: f64);

    /// Get cumulative reward (tracks learning progress).
    fn cumulative_reward(&self) -> f64;

    /// Get total decisions made.
    fn decision_count(&self) -> u64;
}

// ── Stub: MemoryManager ───────────────────────────────────

pub struct StubMemoryManager {
    reward_sum: f64,
    decisions: u64,
}

impl StubMemoryManager {
    pub fn new() -> Self {
        Self {
            reward_sum: 0.0,
            decisions: 0,
        }
    }
}

impl MemoryManagerTrait for StubMemoryManager {
    fn decide(&self, episode: &Episode) -> MemoryAction {
        // Rule-based heuristic (no RL yet)
        if episode.access_count > 5 {
            MemoryAction::Compile
        } else if episode.importance > 0.8 {
            MemoryAction::Add
        } else if episode.importance < 0.2 {
            MemoryAction::Delete
        } else if episode.tags.contains(&"pattern".to_string()) {
            MemoryAction::Abstract
        } else {
            MemoryAction::Noop
        }
    }

    fn update(&mut self, reward: f64) {
        self.reward_sum += reward;
        self.decisions += 1;
    }

    fn cumulative_reward(&self) -> f64 {
        self.reward_sum
    }

    fn decision_count(&self) -> u64 {
        self.decisions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_episode(importance: f64, access: u32, tags: Vec<String>) -> Episode {
        Episode {
            id: 1,
            data: vec![0.0; 8],
            timestamp: 0.0,
            importance,
            access_count: access,
            tags,
        }
    }

    #[test]
    fn test_manager_add_important() {
        let mgr = StubMemoryManager::new();
        let ep = test_episode(0.9, 1, vec![]);
        assert_eq!(mgr.decide(&ep), MemoryAction::Add);
    }

    #[test]
    fn test_manager_delete_unimportant() {
        let mgr = StubMemoryManager::new();
        let ep = test_episode(0.1, 0, vec![]);
        assert_eq!(mgr.decide(&ep), MemoryAction::Delete);
    }

    #[test]
    fn test_manager_compile_frequent() {
        let mgr = StubMemoryManager::new();
        let ep = test_episode(0.5, 10, vec![]);
        assert_eq!(mgr.decide(&ep), MemoryAction::Compile);
    }

    #[test]
    fn test_manager_abstract_pattern() {
        let mgr = StubMemoryManager::new();
        let ep = test_episode(0.5, 2, vec!["pattern".to_string()]);
        assert_eq!(mgr.decide(&ep), MemoryAction::Abstract);
    }

    #[test]
    fn test_manager_reward_tracking() {
        let mut mgr = StubMemoryManager::new();
        mgr.update(0.5);
        mgr.update(0.3);
        assert!((mgr.cumulative_reward() - 0.8).abs() < 0.001);
        assert_eq!(mgr.decision_count(), 2);
    }
}
