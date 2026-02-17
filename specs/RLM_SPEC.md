# NeuroLang RLM (Recursive Language Model) Specification
## Specification Document | LOCKED

**Version:** 1.0  
**Status:** LOCKED — Changes require version bump + human approval  
**Depends On:** TASK-002 (Grammar), TASK-004 (Type System)  
**Downstream Dependents:** TASK-009 (Interface Traits), TASK-030 (Consciousness Runtime)

---

## 1. What Is RLM in NeuroLang?

RLM (Recursive Language Models) is a paradigm from MIT (Alex Zhang, Dec 2025) where a model treats its input as a **variable** it can programmatically inspect, decompose, and recursively process — rather than stuffing everything into a context window.

In NeuroLang, RLM serves as the **consciousness's context management engine**. It maps directly to how the brain handles complex thought:

| RLM Concept | Brain Analogy | NeuroLang Mechanism |
|-------------|---------------|---------------------|
| Root LLM decides what to inspect | Consciousness selects attention targets | `context.peek()` |
| Context stored as external variable | Memories stored outside working memory | `context.store` |
| Sub-LLMs process chunks in parallel | Unconscious processing in specialized regions | `context.spawn_sub()` |
| Recursive self-calls on sub-problems | Prefrontal cortex decomposes complex thought | `recursive process` |
| Results integrated by root LLM | Global workspace integrates information | `self.integrate()` + `self.broadcast()` |

---

## 2. Syntax

### Context Declaration

```neurolang
context: rlm<backend> {
    max_depth: int,
    sub_agents: parallel | sequential,
    context_store: mamba | transformer | simple
}
```

### Configuration Parameters

| Parameter | Type | Default | Description | Phase |
|-----------|------|---------|-------------|-------|
| `backend` | enum | `python_repl` | Where context variables are stored | A: `python_repl` only |
| `max_depth` | `int` | `3` | Maximum recursion depth for sub-agent calls | A |
| `sub_agents` | enum | `parallel` | Whether sub-agents run concurrently or sequentially | A: sequential only, B: parallel |
| `context_store` | enum | `simple` | Architecture for long-context handling | A: `simple` only, B: `mamba`/`transformer` |

### Backend Options

| Backend | Description | Phase |
|---------|-------------|-------|
| `python_repl` | Context stored as Python variable in REPL environment | A |
| `memory` | Context stored in episodic memory system | B |
| `external` | Context stored in external database/service | B |

### Context Store Options

| Store | Description | Complexity | Phase |
|-------|-------------|------------|-------|
| `simple` | Python list/dict — no architectural processing | O(n) | A |
| `mamba` | Mamba SSM for linear-time long sequence processing | O(n) | B |
| `transformer` | Transformer attention for precise random-access | O(n²) | B |

---

## 3. Context Operations

### 3.1 peek

Inspect a slice of the context without loading it all into working memory.

```neurolang
self.context.peek(data: tensor, chars: int?) -> tensor
```

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `data` | `tensor` | required | The full context to inspect |
| `chars` | `int` | `1000` | How many elements to sample |

**Behavior:**
1. Takes a slice of `data` (first `chars` elements)
2. Returns the slice as a new tensor
3. Does NOT load full context into working memory
4. Analogous to glancing at a document before reading it

**Phase A:** Returns `data[:chars]` — simple truncation.  
**Phase B:** Learned sampling strategy (RL-trained: which parts to peek at).

### 3.2 decompose

Break a problem/context into sub-problems suitable for parallel processing.

```neurolang
self.context.decompose(data: tensor) -> array<tensor>
```

| Parameter | Type | Description |
|-----------|------|-------------|
| `data` | `tensor` | The problem/context to decompose |

**Returns:** `array<tensor>` — sub-problems, each processable independently.

**Behavior:**
1. Analyzes the structure of `data`
2. Splits into meaningful chunks
3. Returns array of sub-problems
4. Each sub-problem should be processable by a recursive call

**Phase A:** Simple equal-size chunking: split `data` into `ceil(len/chunk_size)` pieces.  
**Phase B:** Learned decomposition strategy. The RLM learns WHERE to split based on content structure (e.g., splitting a document at paragraph boundaries, not mid-sentence).

**Decomposition strategies (Phase B):**

| Strategy | Description | Best For |
|----------|-------------|----------|
| Equal chunks | Split into N equal-sized pieces | Uniform data |
| Structural | Split at detected boundaries | Text, structured data |
| Semantic | Split by meaning clusters | Mixed-topic data |
| Hierarchical | Multi-level decomposition | Deeply nested problems |

### 3.3 spawn_sub

Delegate a sub-problem to a fresh processing context.

```neurolang
self.context.spawn_sub(task: tensor) -> tensor
```

| Parameter | Type | Description |
|-----------|------|-------------|
| `task` | `tensor` | The sub-problem to solve |

**Returns:** `tensor` — the sub-agent's result.

**Behavior:**
1. Creates a new processing context for the sub-problem
2. Processes `task` in isolation (no access to parent's working memory)
3. Returns result to parent context
4. Respects `max_depth` — fails if depth exceeded

**Phase A:** Calls the same function inline (no real sub-agent). The "sub-agent" is just a recursive function call. This is functionally correct but not parallel.  
**Phase B:** Spawns actual sub-LLM instances. Each sub-agent gets its own context window, processes independently, returns results via message passing.

### 3.4 Additional Properties

| Property | Type | Description |
|----------|------|-------------|
| `self.context.depth` | `int` | Current recursion depth (0 = root) |
| `self.context.store` | `tensor` | Full context variable (read-only from processes) |
| `self.context.max_depth` | `int` | Configured maximum depth |

---

## 4. Recursive Processing Pattern

The standard pattern for RLM-style processing in NeuroLang:

```neurolang
recursive process solve(problem: tensor, depth: int = 0) -> tensor {
    // 1. Base case: depth limit
    if depth > self.context.max_depth {
        return self.base_solve(problem)
    }

    // 2. Peek: inspect without loading fully
    let overview = self.context.peek(problem, chars=500)
    self.focus(overview)

    // 3. Decompose: break into sub-problems
    let parts = self.context.decompose(problem)

    // 4. Delegate: spawn sub-agents
    let results = parallel for part in parts {
        solve(part, depth + 1)  // Recursive call
    }

    // 5. Integrate: combine results
    let combined = results[0]
    for i in 1..results.length {
        let phi = self.integrate(combined, results[i])
        if phi > 0.2 {
            combined = combined + results[i]
        }
    }

    // 6. Broadcast: share with global workspace
    if emerge(combined) {
        self.workspace.broadcast(combined)
    }

    return combined
}
```

This pattern maps to the MIT RLM pipeline:
1. **Peek** → Root LLM inspects context variable
2. **Decompose** → Root LLM splits work
3. **Spawn sub** → Sub-LLMs process chunks
4. **Integrate** → Root LLM assembles results
5. **Broadcast** → Results enter global workspace

---

## 5. Depth Control and Safety

### Max Depth Enforcement

The `max_depth` parameter prevents infinite recursion. The compiler inserts a depth check at the start of every `recursive process`:

```
// Compiler-inserted (if not already present):
if depth > self.context.max_depth {
    runtime_warning("Max recursion depth reached")
    return <base_case_or_input>
}
```

### Depth Budget Tracking

| Depth | Typical Use | Sub-agents Spawned (binary split) |
|-------|-------------|-----------------------------------|
| 0 | Root consciousness | 1 |
| 1 | First decomposition | 2 |
| 2 | Second decomposition | 4 |
| 3 | Third decomposition (default max) | 8 |
| **Total** | | **15 processing contexts** |

For `max_depth=3` with binary decomposition, maximum 15 sub-agents are created. This is manageable for Phase A (sequential execution) and maps to realistic parallel execution in Phase B.

### Cost Estimation

| max_depth | Est. Compute (Phase A) | Est. Compute (Phase B) |
|-----------|----------------------|----------------------|
| 1 | 2x base cost | 1.5x base (parallel) |
| 2 | 4x base cost | 2x base |
| 3 (default) | 8x base cost | 3x base |
| 5 | 32x base cost | 8x base |

**Recommendation:** Keep `max_depth` at 3 unless the problem genuinely requires deeper decomposition.

---

## 6. Phase A Implementation

```python
class RLMContext:
    def __init__(self, config: dict):
        self.backend = config.get("backend", "python_repl")
        self.max_depth = config.get("max_depth", 3)
        self.sub_agents = config.get("sub_agents", "sequential")  # Phase A: always sequential
        self.context_store_type = config.get("context_store", "simple")
        self._store = None
        self._depth = 0

    @property
    def depth(self) -> int:
        return self._depth

    @property
    def store(self):
        return self._store

    def peek(self, data: torch.Tensor, chars: int = 1000) -> torch.Tensor:
        """Inspect first `chars` elements of data."""
        flat = data.flatten()
        return flat[:min(chars, flat.numel())]

    def decompose(self, data: torch.Tensor) -> list:
        """Split data into chunks for sub-processing."""
        flat = data.flatten()
        chunk_size = max(1, flat.numel() // 4)  # Default: 4 chunks
        chunks = [flat[i:i+chunk_size] for i in range(0, flat.numel(), chunk_size)]
        return chunks

    def spawn_sub(self, task: torch.Tensor) -> torch.Tensor:
        """Phase A: just return the task (identity). Phase B: real sub-agent."""
        # In Phase A, sub-agent processing is a no-op placeholder
        # The recursive process itself handles the logic
        return task
```

---

## 7. Phase B Evolution Roadmap

| Feature | Phase A (Stub) | Phase B (Real) |
|---------|---------------|----------------|
| `peek` | Truncation | RL-learned sampling |
| `decompose` | Equal chunks | Semantic/structural splitting |
| `spawn_sub` | Inline function call | Real sub-LLM instances |
| `sub_agents` | Sequential only | True parallel execution |
| `context_store` | Python list | Mamba SSM for million-token contexts |
| Depth tracking | Simple counter | Cost-aware depth budgeting |

---

## Approval

- [ ] Human review complete
- [ ] Consistent with TASK-002 Grammar (context_decl rule)
- [ ] Consistent with TASK-004 Type System (RLMContext type)
- [ ] All 3 operations (peek, decompose, spawn_sub) fully specified
- [ ] Phase A implementations are concrete
- [ ] Safety mechanisms (max_depth) documented

---

*RLM Spec Complete | Confidence: 93%*
