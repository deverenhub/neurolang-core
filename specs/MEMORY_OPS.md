# NeuroLang Memory Operations Specification
## RL-Trained Memory Management | LOCKED

**Version:** 1.0  
**Status:** LOCKED — Changes require version bump + human approval  
**Depends On:** TASK-004 (Type System), TASK-006 (Consciousness Ops)  
**Research Basis:** Memory-R1 (Aug 2025), MemRL (Jan 2026), Mem-α (Sep 2025)

---

## 1. Overview

NeuroLang's memory system has two layers:

1. **Memory Subsystems** — the 4 memory types (working, episodic, semantic, procedural) with their store/recall operations (defined in TASK-006).
2. **Memory Manager** — an RL-trained decision agent that sits ABOVE the memory subsystems and decides WHAT to do with each piece of information.

This spec defines the Memory Manager layer — the 6 operations it can choose, how it makes decisions, and how it learns.

---

## 2. The 6 Memory Actions

| Action | Code | Description | Target Memory | Brain Analogy |
|--------|------|-------------|---------------|---------------|
| **ADD** | `ADD` | Store new episode as-is | Episodic | Encoding a new experience |
| **UPDATE** | `UPDATE` | Merge with existing similar episode | Episodic | Updating a memory with new details |
| **DELETE** | `DELETE` | Remove episode from storage | Episodic | Forgetting irrelevant information |
| **NOOP** | `NOOP` | Do nothing — skip this episode | None | Ignoring background noise |
| **ABSTRACT** | `ABSTRACT` | Extract concept and promote to semantic memory | Episodic → Semantic | Generalizing from experience to knowledge |
| **COMPILE** | `COMPILE` | Extract routine and promote to procedural memory | Episodic → Procedural | Turning repeated practice into automatic skill |

### Action Flow Diagram

```
                     ┌─────────────┐
                     │  Experience  │
                     └──────┬──────┘
                            │
                     ┌──────▼──────┐
                     │   Memory    │
                     │   Manager   │
                     │  .decide()  │
                     └──────┬──────┘
                            │
        ┌───────┬───────┬───┴───┬──────────┬──────────┐
        ▼       ▼       ▼       ▼          ▼          ▼
      ADD    UPDATE   DELETE   NOOP     ABSTRACT   COMPILE
        │       │       │       │          │          │
        ▼       ▼       ▼       │          ▼          ▼
    Episodic Episodic   ×      (skip)   Semantic  Procedural
    (store)  (merge)  (forget)         (add_node) (register)
```

---

## 3. Memory Manager Interface

### decide

Choose an action for a given episode.

```neurolang
self.memory_manager.decide(episode: Episode) -> MemoryAction
```

**Returns:** One of `ADD`, `UPDATE`, `DELETE`, `NOOP`, `ABSTRACT`, `COMPILE`

**Phase A Implementation (Rule-Based):**

```python
class MemoryManager:
    def decide(self, episode) -> str:
        # Rule 1: If very recent and accessed often → NOOP (already processed)
        if episode.access_count > 3:
            return "NOOP"

        # Rule 2: If similar to existing episode → UPDATE
        similar = self._find_similar(episode, threshold=0.9)
        if similar:
            return "UPDATE"

        # Rule 3: If old and never accessed → DELETE
        age_hours = (time.time() - episode.timestamp) / 3600
        if age_hours > 48 and episode.access_count == 0:
            return "DELETE"

        # Rule 4: If pattern repeats 3+ times → COMPILE
        repetitions = self._count_similar_episodes(episode)
        if repetitions >= 3:
            return "COMPILE"

        # Rule 5: If episode connects to existing concepts → ABSTRACT
        connections = self._find_semantic_connections(episode)
        if len(connections) >= 2:
            return "ABSTRACT"

        # Default: ADD
        return "ADD"
```

**Phase B Implementation (RL-Trained):**

The Memory Manager becomes a neural network trained with reinforcement learning:

| Component | Description |
|-----------|-------------|
| **State** | Episode embedding + memory statistics + recent action history |
| **Action space** | {ADD, UPDATE, DELETE, NOOP, ABSTRACT, COMPILE} |
| **Reward** | Downstream task performance after memory operations |
| **Algorithm** | PPO or GRPO (from Memory-R1 research) |
| **Training data** | As few as 152 examples shown effective (Memory-R1) |

### update

Provide a reward signal to the Memory Manager for learning.

```neurolang
self.memory_manager.update(reward: float) -> void
```

| Parameter | Type | Description |
|-----------|------|-------------|
| `reward` | `float` | Quality score (0.0–1.0) measuring memory effectiveness |

**Phase A:** Logs reward for analysis. No actual learning.  
**Phase B:** PPO/GRPO weight update on the Memory Manager's policy network.

### Reward Signal Design

The reward measures "did the memory decisions help with future tasks?"

| Reward Component | Weight | Measurement |
|-----------------|--------|-------------|
| Recall accuracy | 0.3 | Can the system find relevant memories when needed? |
| Storage efficiency | 0.2 | Memory usage vs. capacity |
| Downstream task performance | 0.3 | Did consolidated memories improve reasoning? |
| Novelty preservation | 0.2 | Were surprising/important memories retained? |

```python
def evaluate_memory_quality(self) -> float:
    recall_score = self._test_recall_accuracy()       # 0.0-1.0
    efficiency = 1.0 - (self._memory_usage() / self._capacity())
    task_score = self._run_benchmark_tasks()           # 0.0-1.0
    novelty = self._check_novelty_preservation()       # 0.0-1.0

    return (0.3 * recall_score +
            0.2 * efficiency +
            0.3 * task_score +
            0.2 * novelty)
```

---

## 4. Action Specifications

### ADD

```python
def execute_add(self, episode: Episode):
    self.episodic_memory.store(episode.data, tag=episode.tag or "added")
```

**When to use:** New, distinct experience that doesn't match existing memories.  
**Side effects:** Increases episodic memory size by 1.

### UPDATE

```python
def execute_update(self, episode: Episode):
    similar = self.episodic_memory.recall(episode.data, k=1)[0]
    # Merge: weighted average of embeddings
    merged_data = 0.7 * similar.data + 0.3 * episode.data
    merged_episode = Episode(
        data=merged_data,
        timestamp=max(similar.timestamp, episode.timestamp),
        tag=episode.tag or similar.tag,
        access_count=similar.access_count + 1
    )
    self.episodic_memory.forget(similar)
    self.episodic_memory.store(merged_episode.data, tag=merged_episode.tag)
```

**When to use:** Episode is similar to an existing memory (refining/updating it).  
**Side effects:** Replaces existing episode with merged version. Memory size unchanged.

### DELETE

```python
def execute_delete(self, episode: Episode):
    self.episodic_memory.forget(episode)
```

**When to use:** Episode is irrelevant, outdated, or redundant.  
**Side effects:** Reduces episodic memory size by 1. Irreversible.

### NOOP

```python
def execute_noop(self, episode: Episode):
    pass  # Explicitly do nothing
```

**When to use:** Episode needs no action (already processed, or neutral).  
**Side effects:** None. Episode remains in its current state.

### ABSTRACT

```python
def execute_abstract(self, episode: Episode):
    # Extract generalizable concept from episode
    concept_embedding = self._generalize(episode.data)
    concept = Concept(
        name=self._generate_concept_name(episode),
        embedding=concept_embedding,
        weight=1.0
    )
    self.semantic_memory.add_node(concept)

    # Optionally link to existing concepts
    related = self.semantic_memory.query_by_similarity(concept_embedding, k=3)
    for rel in related:
        self.semantic_memory.add_edge(concept, rel, "related_to")
```

**When to use:** Episode contains generalizable knowledge that should become a concept.  
**Side effects:** Adds node (and possibly edges) to semantic knowledge graph. Original episode unchanged.

### COMPILE

```python
def execute_compile(self, episode: Episode):
    # Extract repeated action pattern as a skill
    skill = Skill(
        name=self._generate_skill_name(episode),
        callable=self._compile_routine(episode),
        invocation_count=0,
        avg_latency_ms=0.0
    )
    self.procedural_memory.register(skill)
```

**When to use:** Episode represents a repeated pattern that should become an automatic skill.  
**Side effects:** Registers new skill in procedural memory. Original episode unchanged.

---

## 5. Dream Consolidation Integration

The Memory Manager's primary execution context is the **dream consolidation cycle**. During dreaming, it processes recent episodes:

```neurolang
process dream_consolidate() -> void {
    self.state.transition_to(DROWSY)
    self.state.transition_to(DREAMING)

    dream {
        let episodes = self.memory.episodic.recent(hours=24)

        for ep in episodes {
            let action = self.memory_manager.decide(ep)

            match action {
                ADD      => self.memory.episodic.store(ep.data, tag="kept"),
                UPDATE   => self.memory.episodic.merge(ep),
                DELETE   => self.memory.episodic.forget(ep),
                NOOP     => {},
                ABSTRACT => {
                    let concept = self.extract_concept(ep)
                    self.memory.semantic.add_node(concept)
                },
                COMPILE  => {
                    let skill = self.compile_skill(ep)
                    self.memory.procedural.register(skill)
                }
            }
        }

        let reward = self.evaluate_memory_quality()
        self.memory_manager.update(reward)
    }

    self.state.transition_to(DROWSY)
    self.state.transition_to(AWAKE)
}
```

The Memory Manager can also be invoked outside of dream cycles (e.g., real-time memory decisions during AWAKE state), but dream consolidation is the primary batch-processing mode.

---

## 6. MemoryAction Enum

Defined as a prelude constant set (not a keyword — see TASK-003):

```rust
// Compiler prelude — always available
enum MemoryAction {
    ADD,
    UPDATE,
    DELETE,
    NOOP,
    ABSTRACT,
    COMPILE,
}
```

These are pattern-matchable in `match` statements without import.

---

## 7. Phase A vs Phase B Comparison

| Aspect | Phase A | Phase B |
|--------|---------|---------|
| Decision logic | Rule-based heuristics | RL-trained neural policy |
| Training | None | PPO/GRPO with 150+ examples |
| Reward | Logged only | Used for policy gradient update |
| ABSTRACT | Simple embedding extraction | Learned concept formation |
| COMPILE | Template-based routine | JIT-compiled optimized skill |
| Action distribution | Deterministic rules | Stochastic policy with exploration |

---

## Approval

- [ ] Human review complete
- [ ] All 6 actions fully specified with implementations
- [ ] Consistent with TASK-004 type system (MemoryAction enum)
- [ ] Consistent with TASK-006 consciousness ops (store/recall)
- [ ] Dream consolidation integration documented
- [ ] Phase A rule-based logic is concrete and testable
- [ ] Phase B RL training path clearly defined

---

*Memory Ops Spec Complete | Confidence: 94%*
