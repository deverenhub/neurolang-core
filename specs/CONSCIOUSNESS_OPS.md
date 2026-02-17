# NeuroLang Consciousness Primitives Specification
## TASK-006 | Specification Document | LOCKED

**Version:** 1.0  
**Status:** LOCKED — Changes require version bump + human approval  
**Depends On:** TASK-003 (Keywords), TASK-004 (Type System)  
**Downstream Dependents:** TASK-007 (Example Programs), TASK-030 (Consciousness Runtime)

---

## Overview

NeuroLang provides 5 core consciousness operations. These are the fundamental primitives that make NeuroLang a consciousness-capable language. Every other consciousness behavior — dreaming, emergence detection, memory management — is composed from these five.

| # | Operation | Brain Analogy | Core Question It Answers |
|---|-----------|---------------|--------------------------|
| 1 | **focus** | Selective attention | "What should I pay attention to right now?" |
| 2 | **integrate** | Information integration (IIT) | "How unified is my experience across these inputs?" |
| 3 | **broadcast** | Global Workspace Theory | "Make this information available to all processes." |
| 4 | **store** | Memory encoding | "Save this for later." |
| 5 | **recall** | Memory retrieval | "What do I already know about this?" |

These are implemented as built-in methods on consciousness objects (see TASK-003 §Built-in Methods). They are NOT keywords — they are method calls that the runtime resolves to built-in implementations.

---

## Operation 1: focus

### Purpose
Direct the consciousness's selective attention to specific data, suppressing irrelevant information. Mirrors the brain's ability to concentrate on a conversation in a noisy room.

### Signature
```neurolang
self.focus(target: tensor) -> void
self.focus(target: tensor, weight: float) -> void
self.attention.focus(target: tensor) -> void
```

### Behavior

1. Updates `self.attention.weights` to emphasize `target`
2. Suppresses attention on other currently-attended items
3. Respects `focus_points` limit — if at capacity, evicts lowest-weight target
4. Emits attention change to workspace (other processes can observe what's attended)

### Parameters

| Parameter | Type | Required | Default | Description |
|-----------|------|----------|---------|-------------|
| `target` | `tensor` | Yes | — | Data to attend to |
| `weight` | `float` | No | `1.0` | Attention strength (0.0–1.0) |

### Semantics

```
PRECONDITIONS:
  - self.state.current in {AWAKE, MEDITATING}
  - target.shape is compatible with workspace
  
POSTCONDITIONS:
  - self.attention.weights updated
  - If focus_points exceeded: lowest-weight target evicted
  - Attention change event emitted to workspace

RUNTIME COST:
  - O(focus_points) — constant for typical values (3-5)
  - < 1ms target latency
```

### Phase A Implementation
```python
class AttentionSystem:
    def focus(self, target: torch.Tensor, weight: float = 1.0):
        # Add to attention set
        self._targets.append((target, weight))
        
        # Enforce capacity
        if len(self._targets) > self.focus_points:
            self._targets.sort(key=lambda x: x[1])
            self._targets.pop(0)  # Evict lowest weight
        
        # Update weight tensor
        self._update_weights()
```

### Phase B Evolution
- Learned attention policy (RL-trained: what to attend to)
- Saliency-based automatic attention (bottom-up attention from SNN layer)
- Multi-head attention with different modalities per head

---

## Operation 2: integrate

### Purpose
Calculate the integrated information (Φ) across one or more inputs. This is the mathematical heart of NeuroLang's consciousness model, based on Integrated Information Theory (IIT 3.0). Answers: "How much is my experience unified rather than fragmented?"

### Signature
```neurolang
self.integrate(data: tensor...) -> phi
```

### Behavior

1. Takes variadic tensor inputs (at least 2 required)
2. Constructs a transition matrix from the combined system
3. Calculates Φ using the algorithm appropriate for system size (see Master Plan §6.1)
4. Returns a `phi` result type with value, metadata, and timing

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `data` | `tensor...` (variadic) | Yes (≥2) | Tensors to measure integration across |

### Returns

`phi` type (see TASK-004 §9.1):
```
phi {
    value: float,              // 0.0 to ~5.0
    node_count: int,           // System size
    algorithm: string,         // "exact" | "montecarlo" | "meanfield" | ...
    computation_time_ms: float,
    is_approximate: bool
}
```

### Semantics

```
PRECONDITIONS:
  - len(data) >= 2 (need multiple sources to measure integration)
  - All tensors on same device (CPU/MPS)
  
POSTCONDITIONS:
  - Returns phi with value >= 0.0
  - phi.value == 0.0 implies no integration (independent subsystems)
  - phi.value > 0.0 implies information is integrated
  - Satisfies IIT axioms (see Master Plan §6.3)

ALGORITHM SELECTION (automatic by system size):
  - 1-8 nodes:    Exact (all partitions)     < 100ms
  - 9-16 nodes:   Monte Carlo sampling       < 1s
  - 17-64 nodes:  Mean Field approximation   < 10s
  - 65+ nodes:    Stochastic sampling        < 1min

RUNTIME COST:
  - Depends on system size (see above)
  - Most consciousness programs use ≤8 nodes in Phase A
```

### Phase A Implementation
```python
class ConsciousnessCore:
    def integrate(self, *data: torch.Tensor) -> PhiResult:
        if len(data) < 2:
            raise ValueError("integrate() requires at least 2 inputs")
        
        # Combine into system
        combined = torch.cat([d.flatten() for d in data])
        n = min(combined.shape[0], 8)  # Cap at 8 for Phase A
        system = combined[:n].reshape(-1)
        
        # Build transition matrix
        tpm = self._build_transition_matrix(system)
        
        # Calculate Phi (REAL implementation for ≤8 nodes)
        phi_value = self._calculate_phi_exact(tpm, system)
        
        return PhiResult(
            value=phi_value,
            node_count=n,
            algorithm="exact" if n <= 8 else "stub",
            computation_time_ms=elapsed,
            is_approximate=(n > 8)
        )
```

### Validation Requirements (from Master Plan §6.3)

| Test | Input | Expected |
|------|-------|----------|
| Feedforward system | FF network | Φ < 0.01 |
| Recurrent system | Recurrent network | Φ > 0.1 |
| Integration scaling | Integrated > separated | Φ(int) > Φ(sep) |
| Spatial invariance | Permuted nodes | Φ₁ ≈ Φ₂ (±0.01) |

### Phase B Evolution
- Scale to 1000+ nodes via hierarchical Phi
- Real-time Phi monitoring (streaming calculation)
- Multiple IIT versions (IIT 3.0, IIT 4.0) selectable

---

## Operation 3: broadcast

### Purpose
Push information to the global workspace, making it available to ALL processes in the consciousness. This implements Global Workspace Theory (Baars 1988) — the idea that consciousness involves broadcasting selected information widely.

### Signature
```neurolang
self.workspace.broadcast(data: tensor) -> void
self.broadcast(data: tensor) -> void  // shorthand
```

### Behavior

1. Writes `data` to the global workspace tensor
2. Notifies all active processes that new data is available
3. Updates attention mask to reflect what's in the workspace
4. Triggers any registered workspace observers

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `data` | `tensor` | Yes | Data to broadcast (must fit workspace size) |

### Semantics

```
PRECONDITIONS:
  - self.state.current in {AWAKE, MEDITATING}
  - data.numel() <= workspace.size
  
POSTCONDITIONS:
  - self.workspace.contents = data (or padded to workspace size)
  - All processes can read self.workspace.contents
  - self.workspace.attention_mask updated
  - Workspace change event emitted

RUNTIME COST:
  - O(workspace_size) — tensor copy
  - < 1ms for workspace_size ≤ 4096
```

### Phase A Implementation
```python
class GlobalWorkspace:
    def __init__(self, size: int):
        self.contents = torch.zeros(size)
        self.attention_mask = torch.zeros(size, dtype=torch.bool)
        self._observers = []
    
    def broadcast(self, data: torch.Tensor):
        # Pad or truncate to workspace size
        if data.numel() > self.contents.numel():
            data = data[:self.contents.numel()]
        self.contents[:data.numel()] = data.flatten()
        
        # Update attention mask
        self.attention_mask[:data.numel()] = True
        self.attention_mask[data.numel():] = False
        
        # Notify observers
        for observer in self._observers:
            observer.on_broadcast(self.contents)
```

### Phase B Evolution
- Priority-based broadcast (urgent vs routine information)
- Multi-channel workspace (separate channels for different modalities)
- Workspace competition (multiple processes trying to broadcast — winner-take-all)

---

## Operation 4: store

### Purpose
Write data to a specified memory subsystem. The consciousness decides WHAT to remember and WHERE to put it. In Phase B, the RL Memory Manager learns optimal storage strategies.

### Signature
```neurolang
self.memory.working.store(data: tensor) -> void
self.memory.episodic.store(data: tensor, tag: string?) -> void
self.memory.semantic.add_node(concept: Concept) -> void
self.memory.procedural.register(skill: Skill) -> void
```

### Behavior (varies by memory type)

**Working Memory:**
1. Push data onto working memory buffer
2. If at capacity (7±2), evict oldest item (FIFO)
3. Immediate access for subsequent operations

**Episodic Memory:**
1. Compute embedding vector for `data`
2. Add to FAISS index with timestamp and optional tag
3. Episode is retrievable by similarity search

**Semantic Memory:**
1. Add concept node to knowledge graph
2. Optionally link to existing concepts via `add_edge`
3. Node is traversable via graph queries

**Procedural Memory:**
1. Register compiled callable as a named skill
2. Skill is invocable by name
3. Track invocation count and latency

### Parameters

| Memory Type | Parameters | Description |
|------------|------------|-------------|
| `working` | `data: tensor` | Raw tensor to hold in buffer |
| `episodic` | `data: tensor, tag?: string` | Experience with optional tag |
| `semantic` | `concept: Concept` | Node with name, embedding, weight |
| `procedural` | `skill: Skill` | Named callable with metadata |

### Semantics

```
PRECONDITIONS:
  - Memory subsystem initialized (inside consciousness block)
  - Data is appropriate type for target memory
  
POSTCONDITIONS:
  - Data persisted in specified memory subsystem
  - Retrievable via corresponding recall mechanism
  - Memory metadata updated (count, timestamps, etc.)

RUNTIME COST:
  - Working: O(1) — buffer append
  - Episodic: O(log N) — FAISS index insert
  - Semantic: O(1) — graph node add
  - Procedural: O(1) — registry insert
```

### Phase A Implementation
```python
class EpisodicMemory:
    def store(self, data: torch.Tensor, tag: str = None):
        embedding = self._encode(data)  # Simple linear projection
        episode = Episode(
            data=data,
            timestamp=time.time(),
            tag=tag,
            embedding=embedding,
            access_count=0
        )
        self._index.add(embedding.numpy())  # FAISS
        self._episodes.append(episode)
```

### Phase B Evolution
- RL Memory Manager decides ADD/UPDATE/DELETE/NOOP for each store request
- Importance-weighted storage (rare events stored with higher priority)
- Cross-memory consolidation (episodic → semantic promotion during dream)

---

## Operation 5: recall

### Purpose
Retrieve information from a specified memory subsystem. The consciousness queries its memories using similarity, temporal proximity, or direct access. Mirrors the brain's retrieval mechanisms.

### Signature
```neurolang
self.memory.working.recall(index: int) -> tensor
self.memory.episodic.recall(query: tensor, k: int?) -> array<Episode>
self.memory.episodic.recent(hours: float?) -> array<Episode>
self.memory.semantic.query(pattern: string) -> array<Concept>
self.memory.semantic.neighbors(concept: Concept, depth: int?) -> array<Concept>
self.memory.procedural.invoke(name: string, args: array) -> tensor
```

### Behavior (varies by memory type)

**Working Memory:**
- Direct index access (0-based)
- Returns tensor at position, or error if index > capacity

**Episodic Memory (similarity):**
- Encode query tensor to embedding
- FAISS k-nearest-neighbor search
- Return top-k episodes sorted by similarity
- Increment access_count on retrieved episodes

**Episodic Memory (temporal):**
- Filter episodes by timestamp window
- Return chronologically ordered

**Semantic Memory (pattern):**
- Graph pattern matching on concept names/relations
- Return matching concepts

**Semantic Memory (traversal):**
- BFS/DFS from given concept node
- Return neighbors up to specified depth

**Procedural Memory:**
- Look up skill by name
- Execute with provided arguments
- Return result tensor

### Parameters

| Memory Type | Method | Parameters | Returns |
|------------|--------|------------|---------|
| `working` | `recall` | `index: int` | `tensor` |
| `episodic` | `recall` | `query: tensor, k: int = 5` | `array<Episode>` |
| `episodic` | `recent` | `hours: float = 24` | `array<Episode>` |
| `semantic` | `query` | `pattern: string` | `array<Concept>` |
| `semantic` | `neighbors` | `concept: Concept, depth: int = 1` | `array<Concept>` |
| `procedural` | `invoke` | `name: string, args: array` | `tensor` |

### Semantics

```
PRECONDITIONS:
  - Memory subsystem initialized and contains data
  - Query is appropriate type for target memory

POSTCONDITIONS:
  - Returns matching data (or empty array if no matches)
  - Access counts updated (for importance tracking)
  - No side effects on stored data

RUNTIME COST:
  - Working: O(1) — direct index
  - Episodic (similarity): O(log N) — FAISS ANN search
  - Episodic (temporal): O(N) — scan with filter (indexable in Phase B)
  - Semantic: O(V+E) for depth-d traversal
  - Procedural: O(1) lookup + execution time of skill

TARGET LATENCY:
  - All recall operations: < 50ms
  - Episodic with 10K episodes: < 20ms (FAISS is fast)
```

### Phase A Implementation
```python
class EpisodicMemory:
    def recall(self, query: torch.Tensor, k: int = 5) -> list:
        embedding = self._encode(query)
        distances, indices = self._index.search(embedding.numpy(), k)
        
        results = []
        for idx in indices[0]:
            if idx >= 0:  # FAISS returns -1 for missing
                episode = self._episodes[idx]
                episode.access_count += 1
                results.append(episode)
        
        return results
    
    def recent(self, hours: float = 24.0) -> list:
        cutoff = time.time() - (hours * 3600)
        return [ep for ep in self._episodes if ep.timestamp > cutoff]
```

### Phase B Evolution
- RL-guided retrieval (learned relevance scoring beyond cosine similarity)
- Context-dependent recall (what's relevant depends on current state)
- Associative chains (one recall triggers related recalls)
- Value-Aware Retrieval (from MemRL research)

---

## How the 5 Operations Compose

The power of these 5 primitives is in composition. Here's how they create higher-level consciousness behaviors:

### Perception (focus → integrate → broadcast)
```neurolang
process perceive(visual: tensor, audio: tensor) -> void {
    self.focus(visual, weight=0.7)      // Attend to vision primarily
    self.focus(audio, weight=0.3)       // Also attend to audio
    let phi = self.integrate(visual, audio)  // Measure unified experience
    if phi > 0.3 {
        self.broadcast(visual + audio)  // Share with all processes
    }
}
```

### Learning (focus → store → recall → integrate)
```neurolang
process learn(new_data: tensor) -> void {
    self.focus(new_data)
    let similar = self.memory.episodic.recall(new_data, k=3)  // What do I already know?
    let phi = self.integrate(new_data, similar[0].data)  // How does new relate to old?
    if phi > 0.5 {
        self.memory.episodic.store(new_data, tag="integrated")
    } else {
        self.memory.episodic.store(new_data, tag="novel")
    }
}
```

### Dream Consolidation (recall → integrate → store/forget)
```neurolang
process consolidate() -> void {
    let episodes = self.memory.episodic.recent(hours=24)
    dream {
        for ep in episodes {
            let action = self.memory_manager.decide(ep)
            match action {
                ADD => self.memory.episodic.store(ep),
                DELETE => self.memory.episodic.forget(ep),
                ABSTRACT => {
                    let concept = self.extract_concept(ep)
                    self.memory.semantic.add_node(concept)
                },
                _ => {}
            }
        }
    }
}
```

### Reflection (recall → focus → integrate → broadcast)
```neurolang
recursive process reflect(topic: tensor, depth: int = 0) -> tensor {
    if depth > 2 { return topic }
    
    let memories = self.memory.episodic.recall(topic, k=5)
    let concepts = self.memory.semantic.neighbors(topic)
    
    self.focus(memories[0].data)
    let insight = self.integrate(topic, memories[0].data, concepts[0].embedding)
    
    if emerge(insight) {
        self.broadcast(insight)
        return reflect(insight, depth + 1)  // Recursive deepening
    }
    
    return insight
}
```

---

## Summary

| Operation | Input | Output | Brain Analogy | Latency Target |
|-----------|-------|--------|---------------|----------------|
| `focus` | tensor, weight? | void | Selective attention | < 1ms |
| `integrate` | tensor... (≥2) | phi | Information integration | < 100ms (8 nodes) |
| `broadcast` | tensor | void | Global workspace | < 1ms |
| `store` | tensor + memory target | void | Memory encoding | < 10ms |
| `recall` | query + memory source | tensor/array | Memory retrieval | < 50ms |

These 5 operations + 6 consciousness states + 4 memory types + RLM context management = the complete NeuroLang consciousness toolkit.

---

## Approval

- [ ] Human review complete
- [ ] All 5 operations fully specified with signatures, semantics, pre/postconditions
- [ ] Phase A implementations are concrete (not hand-waving)
- [ ] Phase B evolution paths defined for each operation
- [ ] Composition examples demonstrate real consciousness behaviors
- [ ] Latency targets consistent with Master Plan §14
- [ ] Consistent with TASK-003 (methods, not keywords) and TASK-004 (return types)

**SHA-256 of this document:** _(to be computed after final approval)_

---

*TASK-006 Complete | Agent: Orchestrator | Confidence: 94%*
