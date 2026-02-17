# NeuroLang Type System Specification
## TASK-004 | Specification Document | LOCKED

**Version:** 1.0  
**Status:** LOCKED — Changes require version bump + human approval  
**Depends On:** TASK-003 (Keywords)  
**Downstream Dependents:** TASK-002 (Grammar), TASK-009 (Type System Traits), TASK-021 (Type Checker)

---

## 1. Design Philosophy

NeuroLang's type system is built on three principles:

1. **Consciousness types are first-class.** The type `consciousness` is not a wrapper around a struct — it is a fundamental composite type with semantic meaning the compiler understands.
2. **Gradual implementation.** Every type has a Phase A stub representation that returns valid but simplified data, and a Phase B real representation that can be swapped in without changing any calling code.
3. **Neuroscience vocabulary.** Types are named after brain concepts, not CS abstractions. A `memory<episodic>` is more expressive to researchers than `VectorStore<f32>`.

---

## 2. Type Categories Overview

| Category | Types | Count |
|----------|-------|-------|
| Primitive Types | `int`, `float`, `bool`, `string` | 4 |
| Core Composite Types | `consciousness`, `tensor`, `memory`, `stream`, `context` | 5 |
| Consciousness Result Types | `phi`, `emergence`, `dream_state` | 3 |
| Collection Types | `array`, `tuple` | 2 |
| Special Types | `void`, `never` | 2 |
| **Total** | | **16** |

---

## 3. Primitive Types

Standard scalar types. These map directly to Rust/Python primitives in the transpiler.

| Type | Syntax | Range / Values | Rust Backend | Python Backend |
|------|--------|----------------|-------------|----------------|
| `int` | `int` | 64-bit signed integer | `i64` | `int` |
| `float` | `float` | 64-bit IEEE 754 | `f64` | `float` |
| `bool` | `bool` | `true`, `false` | `bool` | `bool` |
| `string` | `string` | UTF-8 string | `String` | `str` |

**Type inference:** Numeric literals default to `int`. Decimal literals default to `float`. No implicit int↔float coercion — must be explicit.

```neurolang
let x = 42              // int
let y = 3.14            // float
let z = true            // bool
let name = "NeuroLang"  // string
let phi_val: float = 0  // explicit: int literal coerced to float via annotation
```

---

## 4. Tensor Type

Multi-dimensional array backed by PyTorch. The fundamental data carrier in NeuroLang.

### Syntax

```
tensor<dtype, [dim1, dim2, ...]>
```

### Parameters

| Parameter | Type | Required | Default | Description |
|-----------|------|----------|---------|-------------|
| `dtype` | `f32 \| f64 \| i32 \| i64 \| bool` | No | `f32` | Element data type |
| `shape` | `[int, ...]` | No | `[?]` (dynamic) | Dimensions |

### Examples

```neurolang
let v: tensor<f32, [1024]> = zeros(1024)           // 1D vector
let m: tensor<f32, [64, 64]> = random(64, 64)      // 2D matrix
let img: tensor<f32, [3, 640, 480]> = zeros(3,640,480)  // 3D image
let x = tensor([1.0, 2.0, 3.0])                    // inferred: tensor<f32, [3]>
```

### Operations

| Operation | Syntax | Description |
|-----------|--------|-------------|
| Element access | `t[i]`, `t[i, j]` | Index into dimensions |
| Slice | `t[0..5]`, `t[0..5, :]` | Slice dimensions |
| Arithmetic | `+`, `-`, `*`, `/` | Element-wise (broadcasting rules apply) |
| Matrix multiply | `@` | Matrix multiplication |
| Shape query | `t.shape` | Returns shape as tuple |
| Device transfer | `t.to("mps")`, `t.to("cpu")` | Move between devices |
| Reshape | `t.reshape([dim1, dim2])` | Reshape without copying |

### Backend Mapping

| Phase | Backend | Device | Notes |
|-------|---------|--------|-------|
| A (dev) | PyTorch | MPS (Apple Silicon) / CPU | Full tensor ops |
| A (CI) | PyTorch | CPU | GitHub Actions |
| B | PyTorch | CUDA (multi-GPU) | NVLink/InfiniBand for large models |

---

## 5. Consciousness Type

The primary composite type in NeuroLang. Every program's top-level construct.

### Syntax

```neurolang
consciousness <Name> {
    // Required components
    workspace: global<tensor[<size>]>
    attention: selective<focus_points=<N>>
    
    // Optional components
    sensors?: { ... }
    memory?: { ... }
    context?: rlm<backend> { ... }
    
    // Methods
    process <name>(...) -> <ReturnType> { ... }
}
```

### Sub-Components

A `consciousness` is a composite of several sub-types:

| Component | Type | Required | Description |
|-----------|------|----------|-------------|
| `workspace` | `GlobalWorkspace` | Yes | Central broadcast bus for integrated information |
| `attention` | `AttentionSystem` | Yes | Selective attention with configurable focus points |
| `state` | `ConsciousnessStateMachine` | Auto | State machine (DORMANT→AWAKE→DREAMING etc.) |
| `sensors` | `SensorBlock` | No | Sensory stream declarations |
| `memory` | `MemoryBlock` | No | Memory subsystem declarations |
| `context` | `RLMContext` | No | RLM context management configuration |
| `memory_manager` | `MemoryManager` | Auto (if memory present) | RL-trained memory decision agent |

"Auto" components are injected by the compiler when relevant declarations are present.

### GlobalWorkspace

```neurolang
workspace: global<tensor[1024]>
```

| Property | Type | Description |
|----------|------|-------------|
| `size` | `int` | Workspace tensor width |
| `broadcast(data)` | `fn(tensor) -> ()` | Push data to all processes |
| `contents` | `tensor` | Current workspace contents (read-only) |
| `attention_mask` | `tensor<bool>` | What's currently attended to |

### AttentionSystem

```neurolang
attention: selective<focus_points=3>
```

| Property | Type | Description |
|----------|------|-------------|
| `focus_points` | `int` | Max simultaneous attention targets (default: 3) |
| `focus(target)` | `fn(AttentionTarget) -> ()` | Direct attention |
| `segment(data)` | `fn(tensor) -> [tensor]` | Segment input by attention regions |
| `weights` | `tensor<float>` | Current attention weights (read-only) |

### ConsciousnessStateMachine

Automatically available as `self.state` inside any consciousness block.

| Property | Type | Description |
|----------|------|-------------|
| `current` | `ConsciousnessState` | Current state enum value |
| `phi` | `float` | Current Φ level (adjusted per state) |
| `transition_to(state)` | `fn(ConsciousnessState) -> bool` | Attempt state change |
| `history` | `array<(ConsciousnessState, float)>` | Transition log with timestamps |

Valid states: `DORMANT`, `INITIALIZING`, `AWAKE`, `DROWSY`, `DREAMING`, `MEDITATING`

Transition rules enforced at runtime (see Master Plan §7).

---

## 6. Memory Type

Declares one or more memory subsystems within a consciousness.

### Syntax

```neurolang
memory: {
    working: buffer<7>
    episodic: store<experiences>
    semantic: graph<concepts>
    procedural: skills<compiled>
}
```

### Memory Sub-Types

#### 6.1 WorkingMemory — `buffer<capacity>`

Short-term memory with strict capacity limits.

| Property | Type | Description |
|----------|------|-------------|
| `capacity` | `int` | Max items (typically 7±2) |
| `items` | `array<tensor>` | Current contents |
| `store(data)` | `fn(tensor) -> ()` | Add item (evicts oldest if full) |
| `recall(index)` | `fn(int) -> tensor` | Retrieve by position |
| `clear()` | `fn() -> ()` | Empty working memory |
| `is_full` | `bool` | Whether at capacity |

**Phase A:** In-memory Python list with FIFO eviction.  
**Phase B:** Attention-gated recurrent buffer.

#### 6.2 EpisodicMemory — `store<experiences>`

Timestamped experience storage with similarity retrieval.

| Property | Type | Description |
|----------|------|-------------|
| `store(data, tag?)` | `fn(tensor, string?) -> ()` | Store with optional tag |
| `recall(query, k?)` | `fn(tensor, int?) -> array<Episode>` | Retrieve top-k similar |
| `recent(hours?)` | `fn(float?) -> array<Episode>` | Get recent by time window |
| `forget(episode)` | `fn(Episode) -> ()` | Remove specific episode |
| `merge(episode)` | `fn(Episode) -> ()` | Merge with existing similar |
| `count` | `int` | Total episodes stored |

**Episode type:**
```
Episode {
    data: tensor,
    timestamp: float,
    tag: string?,
    embedding: tensor,
    access_count: int
}
```

**Phase A:** FAISS vector store with cosine similarity.  
**Phase B:** RL-curated store with learned importance weighting.

#### 6.3 SemanticMemory — `graph<concepts>`

Knowledge graph for relational reasoning.

| Property | Type | Description |
|----------|------|-------------|
| `add_node(concept)` | `fn(Concept) -> ()` | Add concept to graph |
| `add_edge(from, to, relation)` | `fn(Concept, Concept, string) -> ()` | Create relationship |
| `query(pattern)` | `fn(string) -> array<Concept>` | Graph pattern matching |
| `neighbors(concept, depth?)` | `fn(Concept, int?) -> array<Concept>` | Traverse relationships |
| `prune(threshold)` | `fn(float) -> int` | Remove low-weight edges |
| `node_count` | `int` | Total concepts |

**Concept type:**
```
Concept {
    name: string,
    embedding: tensor,
    weight: float,
    relations: array<(Concept, string)>
}
```

**Phase A:** NetworkX directed graph with node embeddings.  
**Phase B:** GNN-backed relational reasoning.

#### 6.4 ProceduralMemory — `skills<compiled>`

Compiled skill routines.

| Property | Type | Description |
|----------|------|-------------|
| `register(skill)` | `fn(Skill) -> ()` | Register compiled skill |
| `invoke(name, args)` | `fn(string, array) -> tensor` | Execute skill by name |
| `list()` | `fn() -> array<string>` | List all registered skills |
| `archive(name)` | `fn(string) -> ()` | Deactivate without deleting |
| `optimize(name)` | `fn(string) -> ()` | Optimize frequently-used skill |

**Skill type:**
```
Skill {
    name: string,
    callable: fn(array<tensor>) -> tensor,
    invocation_count: int,
    avg_latency_ms: float
}
```

**Phase A:** Python callable registry.  
**Phase B:** JIT-compiled functions with performance tracking.

---

## 7. Stream Type

Declares a continuous sensory data pipeline. Phase A creates interfaces with stub data generators. Phase B connects real hardware.

### Syntax

```neurolang
stream<format, rate>
```

### Parameters

| Parameter | Example | Description |
|-----------|---------|-------------|
| `format` | `rgb[640,480,3]`, `wave[48000]`, `pressure[1000]` | Data shape per frame |
| `rate` | `30fps`, `48000hz`, `100hz` | Sampling rate |

### Properties

| Property | Type | Description |
|----------|------|-------------|
| `read()` | `fn() -> tensor` | Read current frame (blocks until data available) |
| `read_batch(n)` | `fn(int) -> tensor` | Read N frames |
| `is_active` | `bool` | Whether stream is connected and producing data |
| `format` | `string` | Stream format descriptor |
| `rate` | `float` | Frames/samples per second |

### Optional Streams

Sensor fields use `?` to mark as optional (may not be connected):

```neurolang
sensors: {
    vision?: stream<rgb[640,480,3], 30fps>    // Optional
    audio?: stream<wave[48000], stereo>        // Optional
}
```

Optional streams return `null` from `read()` when not connected. The type checker ensures all accesses to optional streams include null handling.

**Phase A:** Stub streams return random tensors of the correct shape.  
**Phase B:** Real streams connect to cameras, microphones, etc.

---

## 8. Context Type (RLM)

Declares an RLM-style context manager for recursive processing.

### Syntax

```neurolang
context: rlm<backend> {
    max_depth: int,
    sub_agents: parallel | sequential,
    context_store: mamba | transformer | simple
}
```

### Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `backend` | `python_repl \| memory \| external` | `python_repl` | Where context is stored |
| `max_depth` | `int` | `3` | Maximum recursion depth |
| `sub_agents` | `parallel \| sequential` | `parallel` | Sub-LLM execution mode |
| `context_store` | `mamba \| transformer \| simple` | `simple` | Long-context architecture |

### Properties

| Property | Type | Description |
|----------|------|-------------|
| `peek(data, chars?)` | `fn(tensor, int?) -> tensor` | Inspect slice of context |
| `decompose(data)` | `fn(tensor) -> array<tensor>` | Break into sub-problems |
| `spawn_sub(task)` | `fn(tensor) -> Future<tensor>` | Spawn sub-agent on chunk |
| `depth` | `int` | Current recursion depth |
| `store` | `tensor` | Full context (external, not in window) |

**Phase A:** Stub that stores context as Python variable. `decompose` uses simple chunking. `spawn_sub` calls same function inline (no real sub-LLM).  
**Phase B:** Real RLM with sub-LLM delegation, REPL context management, Mamba for long streams.

---

## 9. Consciousness Result Types

Types returned by consciousness operations.

### 9.1 Phi Type

Represents an integrated information measurement.

```neurolang
let result: phi = self.integrate(visual, audio)
```

| Property | Type | Description |
|----------|------|-------------|
| `value` | `float` | Φ value (0.0 to theoretical max, typically <5.0) |
| `node_count` | `int` | System size used for calculation |
| `algorithm` | `string` | Which algorithm was used (exact/montecarlo/meanfield/etc) |
| `computation_time_ms` | `float` | How long the calculation took |
| `is_approximate` | `bool` | Whether approximation was used |

Supports comparison operators: `phi > 0.3`, `phi1 > phi2`

Implicit conversion to `float` for arithmetic: `let total = phi + 0.5`

### 9.2 Emergence Type

Result of emergence detection analysis.

```neurolang
let result: emergence = self.emergence.detect(integrated)
if emerge(integrated) { ... }  // shorthand uses bool conversion
```

| Property | Type | Description |
|----------|------|-------------|
| `is_emergent` | `bool` | Whether emergence was detected |
| `synergy` | `float` | Synergistic information score (0.0–1.0) |
| `downward_causation` | `bool` | Whether downward causation detected |
| `complexity` | `float` | Complexity measure |
| `transition_point` | `int?` | Timestep of phase transition (if detected) |

Implicit conversion to `bool`: returns `is_emergent` value.

### 9.3 DreamState Type

State and content generated during a dream cycle.

```neurolang
dream {
    // Inside dream block, self.dream_state is available
    let content = self.dream_state.generated
}
```

| Property | Type | Description |
|----------|------|-------------|
| `is_active` | `bool` | Whether currently dreaming |
| `cycle_number` | `int` | Which dream cycle |
| `episodes_processed` | `int` | How many episodes processed so far |
| `generated` | `tensor?` | Novel content generated (Phase B: diffusion output) |
| `consolidation_score` | `float` | Quality metric for consolidation |

**Phase A:** Stub with valid structure, `generated` returns `null`.  
**Phase B:** Diffusion model generates novel recombinations.

---

## 10. Collection Types

### 10.1 Array

Dynamically-sized ordered collection.

```neurolang
let items: array<tensor> = [t1, t2, t3]
let names: array<string> = ["alpha", "beta"]
```

| Property | Type | Description |
|----------|------|-------------|
| `length` | `int` | Number of elements |
| `push(item)` | `fn(T) -> ()` | Append item |
| `pop()` | `fn() -> T` | Remove and return last |
| `[index]` | `T` | Access by index |
| `[start..end]` | `array<T>` | Slice |

### 10.2 Tuple

Fixed-size, heterogeneous collection.

```neurolang
let pair: (int, string) = (42, "hello")
let triple: (phi, bool, tensor) = (result, true, data)
```

Access via `.0`, `.1`, `.2` etc.

---

## 11. Special Types

| Type | Description | Usage |
|------|-------------|-------|
| `void` | No return value | `process log(msg: string) -> void { ... }` |
| `never` | Process never returns (infinite loop) | `process run_forever() -> never { ... }` |

---

## 12. Nullability

Optional values use `?` suffix. This is distinct from uninitialized — it means "explicitly may not be present."

```neurolang
let data: tensor? = self.sensors.vision?.read()  // May be null

// Must handle null before using
if data != null {
    self.workspace.broadcast(data)  // type-narrowed to tensor here
}
```

**Rules:**
- Optional fields in sensor blocks use `?` after name: `vision?: stream<...>`
- Optional return types use `?` after type: `fn() -> tensor?`
- Null checking is required by the type checker before accessing optional values
- Phase A: simple null check. Phase B: potential monad-style chaining.

---

## 13. Type Inference Rules

NeuroLang supports local type inference. The programmer can omit types when unambiguous.

| Context | Inference | Example |
|---------|-----------|---------|
| Literal integers | `int` | `let x = 42` |
| Literal decimals | `float` | `let y = 3.14` |
| Literal booleans | `bool` | `let z = true` |
| Literal strings | `string` | `let s = "hello"` |
| Tensor constructor | `tensor<f32, [inferred]>` | `let t = tensor([1.0, 2.0])` |
| Method returns | Return type of method | `let parts = self.context.decompose(data)` |
| Parallel for | `array<T>` where T is body return type | `let results = parallel for x in xs { f(x) }` |
| Phi operations | `phi` | `let p = self.integrate(a, b)` |
| Emergence test | `emergence` | `let e = self.emergence.detect(data)` |

**When inference fails:** The compiler requires an explicit type annotation and emits:  
`"Cannot infer type for 'x'. Add a type annotation: let x: <type> = ..."`

---

## 14. Type Compatibility & Coercion

### Implicit Coercions (allowed automatically)

| From | To | Condition |
|------|----|-----------|
| `phi` | `float` | Always (extracts `.value`) |
| `phi` | `bool` | `phi.value > 0.0` → `true` |
| `emergence` | `bool` | Uses `.is_emergent` |
| `int` | `float` | When assigned to `float` variable |
| `tensor<T, shape>` | `tensor<T, ?>` | Erase static shape |

### Explicit Coercions (require cast syntax)

```neurolang
let x: float = int_val as float
let t: tensor<f64> = f32_tensor as tensor<f64>
```

### No Coercion (type error)

| From | To | Why |
|------|----|-----|
| `string` | `int` | Use `parse_int(s)` |
| `tensor` | `int` | Tensors are not scalars |
| `memory<working>` | `memory<episodic>` | Different memory semantics |
| `consciousness` | anything | Consciousness is not a value type |

---

## 15. Type System Implementation Phases

| Phase | Capability | Confidence |
|-------|-----------|------------|
| Phase A Week 2 | Primitive types, tensor (basic), consciousness structure | 95% |
| Phase A Week 3 | Memory sub-types, stream interfaces, phi/emergence types | 85% |
| Phase A Week 3 | RLM context type (stub), dream_state (stub) | 80% |
| Phase A Week 4 | Full type inference, null safety, coercion rules | 75% |
| Phase B | Generic types, higher-kinded types, dependent types for shapes | Research |

---

## 16. Rust ↔ Python Type Mapping

The compiler (Rust) performs type checking. The transpiler generates Python code. Here's how types map:

| NeuroLang | Rust (Compiler AST) | Python (Generated Code) |
|-----------|-------------------|----------------------|
| `int` | `NLType::Int` | `int` |
| `float` | `NLType::Float` | `float` |
| `bool` | `NLType::Bool` | `bool` |
| `string` | `NLType::String` | `str` |
| `tensor<f32, [N,M]>` | `NLType::Tensor { dtype, shape }` | `torch.Tensor` |
| `consciousness` | `NLType::Consciousness { components }` | `class <Name>(ConsciousnessBase)` |
| `memory<working>` | `NLType::Memory(Working)` | `WorkingMemory(capacity=N)` |
| `memory<episodic>` | `NLType::Memory(Episodic)` | `EpisodicMemory()` |
| `memory<semantic>` | `NLType::Memory(Semantic)` | `SemanticMemory()` |
| `memory<procedural>` | `NLType::Memory(Procedural)` | `ProceduralMemory()` |
| `stream<format, rate>` | `NLType::Stream { format, rate }` | `SensoryStream(format, rate)` |
| `context: rlm<...>` | `NLType::RLMContext { config }` | `RLMContext(config)` |
| `phi` | `NLType::Phi` | `PhiResult` |
| `emergence` | `NLType::Emergence` | `EmergenceResult` |
| `dream_state` | `NLType::DreamState` | `DreamState` |
| `array<T>` | `NLType::Array(Box<NLType>)` | `list[T]` |
| `(T1, T2)` | `NLType::Tuple(Vec<NLType>)` | `tuple[T1, T2]` |
| `T?` | `NLType::Optional(Box<NLType>)` | `Optional[T]` |
| `void` | `NLType::Void` | `None` |

---

## 17. Type Checker Error Messages

The type checker should produce clear, educational error messages:

| Error | Message |
|-------|---------|
| Type mismatch | `"Expected 'tensor', found 'int'. Tensor operations require tensor arguments."` |
| Missing null check | `"'vision' is optional (stream?). Check for null before accessing: if vision != null { ... }"` |
| Wrong memory type | `"Cannot store to 'semantic' memory with raw tensor. Wrap in Concept first: Concept { name: '...', embedding: data }"` |
| Invalid state transition | `"Cannot transition from DORMANT to AWAKE directly. Required path: DORMANT → INITIALIZING → AWAKE"` |
| Phi on non-system | `"integrate() requires at least 2 tensor arguments to measure information integration."` |
| Recursion depth | `"Recursive process 'analyze' exceeds max_depth (3). Add depth check: if depth > MAX { return base_case }"` |

---

## 18. Complete Type Hierarchy Diagram

```
NLType
├── Primitives
│   ├── Int
│   ├── Float
│   ├── Bool
│   └── String
├── Tensor { dtype: DataType, shape: Option<Vec<usize>> }
├── Consciousness { name: String, components: ConsciousnessComponents }
│   ├── GlobalWorkspace { size: usize }
│   ├── AttentionSystem { focus_points: usize }
│   └── ConsciousnessStateMachine
├── Memory
│   ├── Working { capacity: usize }
│   ├── Episodic
│   ├── Semantic
│   └── Procedural
├── Stream { format: StreamFormat, rate: StreamRate }
├── RLMContext { backend, max_depth, sub_agents, context_store }
├── ConsciousnessResults
│   ├── Phi
│   ├── Emergence
│   └── DreamState
├── Collections
│   ├── Array(Box<NLType>)
│   └── Tuple(Vec<NLType>)
├── Optional(Box<NLType>)
├── Void
└── Never
```

---

## Approval

- [ ] Human review complete
- [ ] All 8 Master Plan types covered (consciousness, tensor, stream, memory, rlm, phi, emergence, dream_state ✅)
- [ ] Plus 8 additional types for completeness (primitives, collections, special, optional)
- [ ] Consistent with TASK-003 Keywords
- [ ] Phase A vs Phase B boundaries clearly marked
- [ ] Rust ↔ Python mapping complete for transpiler

**SHA-256 of this document:** _(to be computed after final approval)_

---

*TASK-004 Complete | Agent: Orchestrator | Confidence: 94%*
