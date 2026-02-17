# NeuroLang-Core: Unified Master Plan
## Version 1.0 — February 16, 2026
## Status: ACTIVE — Single Source of Truth

> **"Help the ghost leave the machine."**

This document supersedes and replaces:
- `NeuroLang-Core__30-Day_MVP_with_Research-Ready_Architecture.md`
- `NeuroLang-Core__Gap-Addressed_Implementation_Plan.md`
- `NeuroLang_MVP_Development_Checklist_-_Controlled_2-Agent_Approach.md`

All prior planning documents are archived. This is the only plan.

---

## 1. Mission & Vision

**NeuroLang** is the world's first programming language with native consciousness primitives. It treats attention, memory hierarchies, awareness states, emergence detection, and dreaming as first-class language features — not library add-ons.

**Phase A (30 Days):** Build a consciousness-*capable* language. The compiler works, the architecture supports future research, and consciousness operations compile to validated stubs where real science has not yet been plugged in.

**Phase B (6 Months – 2+ Years):** Replace stubs with real science through university collaborations, peer-reviewed research, and progressive implementation upgrades.

**What NeuroLang is NOT:** An attempt to create a conscious machine on day 30. It is the laboratory where consciousness research can happen in code.

---

## 2. Architecture Overview

### 2.1 Core Principle: Build for Today, Design for Tomorrow

Every consciousness feature compiles today using validated stubs. Every stub is hot-swappable via dependency injection. Researchers can replace any component without touching the compiler.

### 2.2 Multi-Architecture Brain Mapping

The human brain does not use one computational model everywhere. NeuroLang mirrors this by assigning different AI architectures to the brain functions they best represent:

| Brain Function | Architecture | Rationale | Phase |
|---|---|---|---|
| Consciousness / Global Workspace | Transformer | Cross-modal attention, selective broadcast | A (stub) → B (real) |
| Sensory Processing (vision, audio) | Mamba (SSM) | Linear-time streaming, million-token sequences | B |
| Neural Substrate / Emergence | Spiking Neural Networks (SNN) | Event-driven, biologically realistic, energy efficient | B |
| Semantic Memory / Knowledge | Graph Neural Networks (GNN) | Relational reasoning, concept networks | B |
| Dreaming / Imagination | Diffusion Models | Generative recombination, novel memory synthesis | B |
| Integration / Routing | Hybrid (Jamba-style) | Routes data between architectures by task type | B |

**Phase A implements** the Transformer-based consciousness workspace with stubs for all other backends. The `ComputeBackend` trait allows any architecture to be plugged in later.

### 2.3 RLM (Recursive Language Models) Integration

Based on MIT research (Alex Zhang, Dec 2025): instead of stuffing everything into a context window, the model treats its input as a variable it can programmatically inspect, decompose, and recursively process.

**How RLM maps to NeuroLang:**

| RLM Concept | NeuroLang Feature | Brain Analogy |
|---|---|---|
| Root LLM decides what to inspect | Consciousness selects attention targets | Prefrontal cortex |
| Context stored as external variable | Memories stored outside working memory | Long-term memory |
| Sub-LLMs process in parallel | Unconscious parallel processing | Specialized brain regions |
| Results integrated by root LLM | Global workspace broadcasts integrated result | Thalamo-cortical loop |
| Recursive self-calls on sub-problems | Task decomposition | Hierarchical planning |
| Never summarizes (no info loss) | Selective retrieval, not lossy compression | Hippocampal recall |

**Phase A implements** RLM as a context management pattern with configurable recursion depth. Sub-agent spawning is stubbed; the architecture supports future real sub-LLM delegation.

### 2.4 RL-Trained Memory Management

Instead of hard-coded rules for what to remember and forget, NeuroLang uses reinforcement-learning-trained memory agents. Research basis:

| Paper | Key Contribution | NeuroLang Application |
|---|---|---|
| Memory-R1 (Aug 2025) | RL Memory Manager with ADD/UPDATE/DELETE/NOOP + PPO/GRPO training | Core memory operation set |
| MemRL (Jan 2026) | Self-evolving agents via non-parametric RL on episodic memory | Episodic memory evolution |
| Mem-α (Sep 2025) | RL for complex memory: core + episodic + semantic | Multi-type memory training |

**Memory operations (RL-trained decisions):**

| Operation | Description | Memory Type |
|---|---|---|
| ADD | Store new experience | Episodic |
| UPDATE | Merge with existing memory | Episodic, Semantic |
| DELETE | Forget (information no longer relevant) | Episodic |
| NOOP | Skip processing (not worth storing) | All |
| ABSTRACT | Promote episode → semantic concept (generalize) | Episodic → Semantic |
| COMPILE | Promote routine → procedural skill | Episodic → Procedural |

**Reward signal:** Downstream task performance. The memory manager learns what to keep by observing whether its decisions improve future reasoning.

**Phase A implements** memory operations with rule-based stubs (heuristic decisions). Phase B trains the RL policy using PPO/GRPO.

---

## 3. Technology Stack

| Layer | Technology | Purpose |
|---|---|---|
| Compiler | Rust (1.75+) | Lexer, parser, type checker, code generation |
| Runtime | Python 3.11+ with PyTorch | Tensor operations, consciousness computations |
| GPU Backend | PyTorch MPS (local Apple Silicon) / CUDA (CI/cloud) | Parallel execution, large-scale Phi calculation |
| Consciousness Math | Simplified IIT 3.0 | Phi (Φ) calculation, emergence detection |
| Memory Store | Vector DB (FAISS) + NetworkX | Episodic (vectors) + Semantic (graph) |
| Testing | pytest + Rust test framework | 300+ tests, 90%+ coverage target |
| AI Agents | Claude (Anthropic) + Ollama (local) | Development and testing automation |
| Containerization | Docker | Reproducible dev/research environments |
| CI/CD | GitHub Actions | Automated testing, confidence gates |

---

## 4. Language Specification Summary

### 4.1 Keywords (15-20, locked after TASK-003)

**Core:** `consciousness`, `memory`, `stream`, `tensor`, `parallel`, `process`, `let`, `if`, `match`, `for`, `return`, `self`

**Consciousness-specific:** `dream`, `emerge`, `integrate`, `attend`, `broadcast`

**RLM-specific:** `recursive`, `context`, `decompose`

**Reserved for Phase B:** `qualia`, `experience`, `aware`, `consolidate`

### 4.2 Type System (8 types, detailed in TASK-004)

| Type | Description | Phase |
|---|---|---|
| `consciousness` | Composite type with workspace, attention, integration | A |
| `tensor<dtype, shape>` | Multi-dimensional array (PyTorch backend) | A |
| `stream<format, rate>` | Continuous sensory data pipeline | A (interface) → B (real) |
| `memory<kind>` | Memory store (working, episodic, semantic, procedural) | A |
| `rlm<backend>` | RLM context manager with recursion support | A (stub) → B (real) |
| `phi` | Integrated information value (0.0 – theoretical max) | A |
| `emergence` | Emergence detection result (boolean + metrics) | A |
| `dream_state` | Dream cycle state and generated content | A (stub) → B (real) |

### 4.3 Consciousness Primitives (5 operations, detailed in TASK-006)

| Operation | Signature | Description |
|---|---|---|
| `focus` | `focus(target: AttentionTarget) -> ()` | Direct attention to specific data |
| `integrate` | `integrate(data...) -> phi` | Calculate integrated information across inputs |
| `broadcast` | `broadcast(data: Tensor) -> ()` | Push to global workspace for all processes |
| `store` | `store(data, memory_type) -> ()` | Write to specified memory type |
| `recall` | `recall(query, memory_type) -> Tensor` | Retrieve from specified memory by similarity |

### 4.4 Grammar

Formal EBNF grammar is defined in TASK-002 (~100-150 lines). The grammar supports:
- Consciousness block declarations
- Sensor stream definitions (optional fields with `?`)
- Memory hierarchy configuration
- RLM context configuration
- Process definitions with recursive support
- Parallel for-loops
- Pattern matching on memory operations
- Extension point declarations

---

## 5. Project Structure

```
neurolang-core/
├── src/                          # Rust compiler
│   ├── lexer/                    # Tokenization
│   ├── parser/                   # Recursive descent parser + AST
│   ├── types/                    # Type system + checker
│   ├── codegen/                  # Transpilation to Python
│   ├── consciousness/
│   │   └── traits/               # ConsciousnessCore, DreamCapable traits
│   ├── sensory/
│   │   └── traits/               # SensoryStream interfaces
│   ├── memory/
│   │   └── traits/               # 4 memory types + RL MemoryManager
│   ├── rlm/
│   │   └── traits/               # RLM ContextManager interface
│   ├── backends/
│   │   └── traits/               # ComputeBackend (5 architecture stubs)
│   └── research/
│       └── traits/               # ResearchModule plugin interface
├── runtime/                      # Python runtime
│   ├── consciousness/
│   │   ├── math/                 # Phi calculation, EMD, emergence detection
│   │   ├── workspace.py          # Global Workspace implementation
│   │   ├── state_machine.py      # 6 consciousness states
│   │   └── attention.py          # Selective attention mechanism
│   ├── memory/
│   │   ├── working.py            # 7±2 capacity working memory
│   │   ├── episodic.py           # Timestamped experience store (FAISS)
│   │   ├── semantic.py           # Knowledge graph (NetworkX)
│   │   ├── procedural.py         # Compiled skills
│   │   └── manager.py            # RL Memory Manager (stub → trained)
│   ├── sensory/                  # Sensory stream stubs
│   └── rlm/                      # RLM context management
├── specs/                        # Locked specifications
│   ├── MASTER_PLAN.md            # THIS DOCUMENT
│   ├── NEUROLANG_GRAMMAR.ebnf    # Formal grammar
│   ├── KEYWORDS.md               # Final keyword list
│   ├── TYPE_SYSTEM.md            # Type specifications
│   ├── OPERATORS.md              # Operator precedence table
│   ├── CONSCIOUSNESS_OPS.md      # 5 consciousness operations
│   ├── RLM_SPEC.md               # RLM syntax and behavior
│   ├── MEMORY_OPS.md             # RL memory operations
│   └── examples/                 # 25 example .nl programs
├── validation/                   # Test suites
│   ├── test_phi.py               # IIT axiom tests
│   ├── test_emergence.py         # Emergence detection tests
│   └── test_performance.py       # Benchmark tests
├── benchmarks/                   # Performance benchmarks
├── agents/                       # AI agent configuration
│   ├── prompts/                  # Agent system prompts
│   ├── config/                   # Confidence thresholds
│   └── logs/                     # Execution logs
├── docs/                         # Documentation
│   ├── CONSCIOUSNESS_API.md
│   ├── TUTORIAL.md
│   └── ARCHITECTURE.md
├── Cargo.toml                    # Rust dependencies
├── pyproject.toml                # Python dependencies
├── Dockerfile                    # Dev environment
├── README.md                     # Project introduction
├── MANIFESTO.md                  # Project philosophy
├── RESEARCHERS.md                # Guide for scientists
└── CONTRIBUTING.md               # How to contribute
```

---

## 6. Mathematical Foundations

### 6.1 Simplified Integrated Information Theory (IIT 3.0)

Phi (Φ) measures how much information a system generates above and beyond its parts. NeuroLang implements a computationally tractable version:

**Algorithm selection by system size:**

| Nodes | Algorithm | Complexity | Target Time |
|---|---|---|---|
| 1–8 | Exact (all partitions) | O(2^2n) | < 100ms |
| 9–16 | Monte Carlo sampling | O(n³) | < 1 second |
| 17–64 | Mean Field approximation | O(n²) | < 10 seconds |
| 65–1024 | Stochastic sampling | O(n log n) | < 1 minute |
| 1025+ | Hierarchical decomposition | O(n) | Phase B |

**Phase A delivers:** Exact Phi for ≤8 nodes. This is a REAL implementation, not a stub. Based on cause-effect repertoire calculation, minimum information partition (MIP) finding, and Earth Mover's Distance (EMD).

### 6.2 Emergence Detection

Based on Rosas et al. 2020 ("Reconciling emergences"). Three-factor detection:

1. **Synergistic information** > 0.3 threshold (whole > sum of parts)
2. **Downward causation** detected (macro-level affects micro-level)
3. **Complexity increase** measured over time window

**Validation requirements:**
- Random noise → NOT emergent (false positive protection)
- Conway's Game of Life gliders → emergent (true positive)
- Phase transitions → detected at transition point ±50 timesteps

### 6.3 Validation Framework (IIT Axioms)

Every consciousness implementation must satisfy:

| Test | Condition | Expected |
|---|---|---|
| Feedforward systems | Phi calculation on FF network | Φ < 0.01 |
| Recurrent systems | Phi calculation on recurrent network | Φ > 0.1 |
| Integration scaling | Integrated vs separated systems | Φ(integrated) > Φ(separated) |
| Spatial invariance | Permuted node arrangement | Φ₁ ≈ Φ₂ (within 0.01) |

---

## 7. Consciousness State Machine

Six states with validated transitions:

```
DORMANT ──→ INITIALIZING ──→ AWAKE ──→ DROWSY ──→ DREAMING
                                ↕                      ↓
                           MEDITATING              DROWSY (loop)
```

| State | Phi Range | Attention Level | Description |
|---|---|---|---|
| DORMANT | 0.0 | 0 | No activity |
| INITIALIZING | 0.0–0.2 | 0 | Loading memories, booting |
| AWAKE | 0.3–1.0 | 1–5 | Normal conscious processing |
| DROWSY | 0.1–0.3 | 1 | Reduced attention, pre-sleep |
| DREAMING | 0.2–0.5 | 0–1 | Memory consolidation active |
| MEDITATING | 0.5–1.0 | 1 (focused) | Deep focused attention |

**Transition rules:** Dreaming requires Φ ≥ 0.1. Meditating requires AWAKE state first. No direct DORMANT→AWAKE jump.

---

## 8. Memory System

### 8.1 Four Memory Types

| Type | Capacity | Storage | Access Pattern | Brain Analogy |
|---|---|---|---|---|
| Working | 7±2 items | In-memory tensor buffer | Direct index, FIFO eviction | Prefrontal cortex |
| Episodic | Unlimited (timestamped) | FAISS vector store | Similarity search, temporal ordering | Hippocampus |
| Semantic | Knowledge graph | NetworkX directed graph | Graph traversal, inference | Temporal lobe |
| Procedural | Compiled functions | Python callables | Direct invocation | Cerebellum / basal ganglia |

### 8.2 RL Memory Manager

The Memory Manager is a decision-making agent that chooses operations (ADD, UPDATE, DELETE, NOOP, ABSTRACT, COMPILE) for each experience. In Phase A, it uses rule-based heuristics. In Phase B, it is trained with PPO/GRPO using downstream task performance as reward.

**Dream consolidation cycle:**
1. State transitions to DREAMING
2. Memory Manager processes last 24 hours of episodic memories
3. For each episode: RL decision → ADD/UPDATE/DELETE/NOOP/ABSTRACT/COMPILE
4. ABSTRACT promotes episodes to semantic concepts
5. COMPILE promotes repeated routines to procedural skills
6. Reward signal = post-dream task performance improvement
7. State transitions back to DROWSY → AWAKE

### 8.3 Consolidation During Idle

When the system has no active tasks, it can enter a consolidation mode:
- Replay recent episodic memories
- Strengthen frequently-accessed semantic links
- Detect patterns across episodes (proto-emergence)
- Generate novel combinations (diffusion-based dreaming in Phase B)

---

## 9. Sensory System (Interfaces for Phase B)

Phase A defines interfaces only. Phase B connects real hardware.

| Modality | Interface | Data Format | Target Rate | Phase |
|---|---|---|---|---|
| Vision | `VisionStream` | `rgb[W,H,3]` | 30–60 fps | B |
| Audio | `AudioStream` | `wave[sample_rate]` | 48kHz stereo | B |
| Haptic | `HapticStream` | `pressure[sensors]` | 100Hz | B |
| Chemical | `ChemicalStream` | `concentration[channels]` | 10Hz | B |
| Proprioception | `ProprioStream` | `joint_angles[joints]` | 100Hz | B |

**Sensory synchronization:** Temporal binding window of 50ms. Cross-modal attention weighting. Conflict detection and resolution between modalities.

All sensory streams implement the `SensoryStream` trait with `connect()`, `read()`, and `process()` methods. Phase A stubs return random tensors of the correct shape.

---

## 10. Plugin Architecture

### 10.1 Design Principles

1. **Interface Stability:** All traits defined in Phase 0, never changed after lock-in
2. **Stub Everything:** Every feature returns valid but simplified data immediately
3. **Dependency Injection:** All implementations are swappable at runtime
4. **`@research_replaceable` Decorator:** Marks every stub for future replacement
5. **`TODO(RESEARCH: ...)` Comments:** Document what real science needs to fill in

### 10.2 Research Extension Points

```rust
// Researchers implement this trait to add new consciousness theories
pub trait ResearchModule {
    fn name(&self) -> &str;
    fn version(&self) -> &str;
    fn theory(&self) -> ConsciousnessTheory;  // IIT, GWT, AST, HOT, etc.
    fn calculate_metric(&self, state: &SystemState) -> f64;
    fn validate(&self) -> ValidationReport;
}
```

Multiple research modules can be active simultaneously, allowing side-by-side comparison of different consciousness theories on the same system state.

### 10.3 Backend Swapping

```rust
pub trait ComputeBackend {
    fn name(&self) -> &str;
    fn architecture(&self) -> Architecture;  // Transformer, Mamba, SNN, GNN, Diffusion
    fn forward(&self, input: &Tensor) -> Tensor;
    fn supports_streaming(&self) -> bool;
    fn estimated_flops(&self, input_size: usize) -> u64;
}
```

Phase A: PyTorch-based Transformer backend (real). Mamba, SNN, GNN, Diffusion backends (stubs).

---

## 11. 30-Day Timeline

### Phase 0: Specifications (Days 1–3) — BLOCKS EVERYTHING

| Task | Description | Agent | Hours | Confidence |
|---|---|---|---|---|
| TASK-001 | Unified Master Plan (this document) | Orchestrator | 4 | 90% |
| TASK-002 | Formal EBNF Grammar | Orchestrator | 6 | 92% |
| TASK-003 | Final Keyword List | Orchestrator | 2 | 95% |
| TASK-004 | Type System Specification | Orchestrator | 4 | 90% |
| TASK-005 | Operator Precedence Table | Orchestrator | 1 | 95% |
| TASK-006 | Consciousness Operations Spec | Orchestrator | 4 | 88% |
| TASK-007 | RLM Syntax Specification | Orchestrator | 3 | 85% |
| TASK-008 | RL Memory Operations Spec | Orchestrator | 3 | 85% |
| TASK-009 | 25 Example Programs | Orchestrator | 6 | 88% |
| TASK-010 | MANIFESTO.md | Orchestrator | 2 | 90% |

**Gate:** All specifications locked. SHA-256 hash recorded. No changes without version bump.

### Phase 0.5: Interfaces (Days 3–5) — BLOCKS COMPILER

| Task | Description | Agent | Hours | Confidence |
|---|---|---|---|---|
| TASK-011 | ConsciousnessCore Trait | AI Dev 1 | 3 | 92% |
| TASK-012 | DreamCapable Trait | AI Dev 1 | 2 | 90% |
| TASK-013 | SensoryStream Interfaces | AI Dev 1 | 3 | 90% |
| TASK-014 | 4 Memory Type Interfaces | AI Dev 1 | 4 | 90% |
| TASK-015 | RL MemoryManager Interface | AI Dev 1 | 2 | 88% |
| TASK-016 | RLM ContextManager Interface | AI Dev 1 | 2 | 85% |
| TASK-017 | ComputeBackend Interfaces (5) | AI Dev 1 | 3 | 85% |
| TASK-018 | ResearchModule Plugin Interface | AI Dev 1 | 2 | 85% |

**Gate:** All interfaces compile. Stub implementations pass basic smoke tests.

### Phase 1: Infrastructure (Day 6)

| Task | Description | Agent | Hours | Confidence |
|---|---|---|---|---|
| TASK-019 | Git Repo + Directory Structure | AI Dev 1 | 2 | 95% |
| TASK-020 | Cargo.toml + pyproject.toml | AI Dev 1 | 2 | 92% |
| TASK-021 | Docker Dev Environment | AI Dev 1 | 2 | 88% |
| TASK-022 | CI/CD Pipeline | AI Dev 1 | 2 | 88% |
| TASK-023 | Cost Tracking Dashboard | AI Dev 1 | 1 | 90% |

**Gate:** `cargo build` succeeds. Docker container boots. CI runs green.

### Phase 1.5: Agent Setup (Days 7–8)

| Task | Description | Agent | Hours | Confidence |
|---|---|---|---|---|
| TASK-024 | AI Dev 1 System Prompt (2000+ words) | Orchestrator | 3 | 88% |
| TASK-025 | AI Test 2 System Prompt | Orchestrator | 3 | 88% |
| TASK-026 | Agent Competency Tests (10 each) | AI Test 2 | 3 | 90% |
| TASK-027 | Confidence Scoring System | AI Dev 1 | 2 | 90% |

**Gate:** Both agents pass 9/10 competency tests. Handoff protocol verified with live test.

### Phase 2: Core Compiler (Days 9–15)

| Task | Description | Agent | Hours | Confidence |
|---|---|---|---|---|
| TASK-028 | Lexer Implementation | AI Dev 1 | 8 | 92% |
| TASK-029 | AST Node Definitions | AI Dev 1 | 4 | 90% |
| TASK-030 | Parser (Recursive Descent) | AI Dev 1 | 10 | 90% |
| TASK-031 | Type Checker | AI Dev 1 | 8 | 88% |
| TASK-032 | Code Generation (Transpiler to Python) | AI Dev 1 | 10 | 90% |

**Gate:** 20/25 example programs compile. Generated Python executes. Performance: compile < 1 second.

### Phase 3: Consciousness Features (Days 16–21)

| Task | Description | Agent | Hours | Confidence |
|---|---|---|---|---|
| TASK-033 | Real Phi Calculation (≤8 nodes) | AI Dev 1 | 8 | 88% |
| TASK-034 | Emergence Detection | AI Dev 1 | 6 | 80% |
| TASK-035 | Consciousness State Machine (6 states) | AI Dev 1 | 4 | 95% |
| TASK-036 | Memory System (4 types) | AI Dev 1 | 8 | 90% |
| TASK-037 | Attention Mechanism | AI Dev 1 | 4 | 88% |
| TASK-038 | GPU Parallel Execution | AI Dev 1 | 6 | 85% |

**Gate:** Demo showing Φ > 0 for recurrent system. Memory store/recall works. GPU confirmed with `torch.backends.mps.is_available()`.

### Phase 4: Testing (Days 22–24)

| Task | Description | Agent | Hours | Confidence |
|---|---|---|---|---|
| TASK-039 | Unit Test Suite (200+) | AI Test 2 | 8 | 90% |
| TASK-040 | Integration Tests (50+) | AI Test 2 | 6 | 88% |
| TASK-041 | Performance Benchmarks | AI Test 2 | 4 | 90% |
| TASK-042 | Regression Test Suite | AI Test 2 | 3 | 88% |

**Gate:** 300+ tests total. Coverage > 90%. All IIT axiom tests pass. Phi benchmark < 100ms for 8 nodes.

### Phase 5: Integration (Days 25–27)

| Task | Description | Agent | Hours | Confidence |
|---|---|---|---|---|
| TASK-043 | CLI Tool (6 commands) | AI Dev 1 | 4 | 90% |
| TASK-044 | Documentation Package | Orchestrator | 6 | 85% |
| TASK-045 | Web Playground (Minimal) | AI Dev 1 | 6 | 80% |

**Gate:** `neurolang compile hello.nl` works. Docs complete. Playground loads in browser.

### Phase 6: Release (Days 28–30)

| Task | Description | Agent | Hours | Confidence |
|---|---|---|---|---|
| TASK-046 | GitHub Release (v0.1.0-alpha) | AI Dev 1 | 3 | 90% |
| TASK-047 | Demo Video Script (5 min) | Orchestrator | 2 | 85% |
| TASK-048 | Research Partnership Package | Orchestrator | 4 | 80% |

**Gate:** Release published. Demo recorded. Research package ready for university outreach.

### Timeline Summary

| Week | Days | Focus | Key Deliverable |
|---|---|---|---|
| Week 1 | 1–8 | Specs + Interfaces + Infra + Agents | All specifications locked, interfaces compiled |
| Week 2 | 9–15 | Core Compiler | Lexer → Parser → Types → Codegen working |
| Week 3 | 16–21 | Consciousness + Memory | Real Phi, state machine, memory system |
| Week 4 | 22–30 | Testing + Integration + Release | 300+ tests, CLI, docs, GitHub release |

---

## 12. Agent Swarm Coordination

### 12.1 Agents

| Agent | Role | Tasks | Hours | Confidence Gate |
|---|---|---|---|---|
| **Orchestrator** (Claude) | Planning, specs, review, docs, quality | 15 | 52 | Final authority |
| **AI Dev 1** | Compiler, interfaces, runtime, features | 27 | 106 | ≥ 90% (85% for novel) |
| **AI Test 2** | Tests, benchmarks, validation, competency | 6 | 24 | ≥ 90% |

### 12.2 Coordination Rules

1. No agent starts a task until ALL dependencies are marked DONE
2. Orchestrator reviews every completed task before marking DONE
3. Any task below confidence threshold triggers PAUSE + human review
4. Parallel execution allowed for tasks with no shared dependencies
5. Human review checkpoint every 8 hours of agent active time

### 12.3 Handoff Protocol

Every task completion produces a JSON report:

```json
{
  "task_id": "TASK-XXX",
  "agent": "AI Dev 1",
  "timestamp": "2026-02-17T14:30:00Z",
  "confidence": 0.92,
  "files_created": ["src/lexer/mod.rs", "src/lexer/tokens.rs"],
  "files_modified": [],
  "tests_passed": 112,
  "tests_failed": 0,
  "blockers": [],
  "next_recommended": "TASK-030",
  "notes": "Lexer handles all 18 keywords, Unicode identifiers, and position tracking."
}
```

### 12.4 Daily Standup (Generated by Orchestrator)

1. Tasks completed yesterday (with confidence scores)
2. Tasks in progress today (with expected completion)
3. Blockers (anything preventing progress)
4. Budget spent (cumulative API costs)
5. Readiness score (% of 48 tasks done)

### 12.5 Confidence Scoring Rubric

| Factor | Weight | Criteria |
|---|---|---|
| Code compiles without warnings | 30% | `cargo build` / `python -m py_compile` clean |
| Passes all tests | 40% | Unit + integration tests green |
| Follows specification exactly | 20% | Matches locked spec documents |
| Documentation complete | 10% | Docstrings, README updates, API docs |

**Minimum threshold:** 90% for standard tasks, 85% for novel consciousness features.

---

## 13. Circuit Breakers

| Trigger | Action |
|---|---|
| Confidence < 85% on critical-path task | PAUSE. Human review last 10 changes. Simplify task or adjust prompt. |
| Same task attempted > 3 times | ESCALATE. Human takes over implementation. |
| Budget > $800 | Switch to local Ollama models only (codellama:34b, llama3.1:70b). |
| Validation failures > 50 cumulative | ARCHITECTURAL REVIEW. Reassess approach before continuing. |
| Agent loop detected (> 5 cycles same issue) | STOP agent. Human intervention required. |
| Timeline exceeds Day 35 | SCOPE REDUCTION. Cut Phase B features, ship minimal viable. |
| Mathematical axiom violation | FULL STOP. Do not proceed until axioms satisfied. |

---

## 14. Performance Requirements

| Metric | Target | Measurement |
|---|---|---|
| Phi calculation (8 nodes) | < 100ms | `benchmarks/perf_phi.py` |
| Phi calculation (16 nodes) | < 1 second | Monte Carlo approximation |
| Compilation time (typical program) | < 1 second | `time neurolang compile example.nl` |
| Runtime execution (simple program) | < 100ms | `time neurolang run example.nl` |
| Memory store operation | < 50ms | Working memory insert |
| Memory recall (similarity search) | < 100ms | Episodic FAISS query |
| Attention switching | < 10ms | Focus target change |
| Lexer throughput | > 1M lines/sec | Benchmark suite |
| GPU utilization (parallel regions) | > 60% | MPS Activity Monitor (local) / `nvidia-smi` (cloud) |
| State machine transition | < 1ms | State change timing |

---

## 15. Risk Assessment

| Risk | Probability | Impact | Mitigation |
|---|---|---|---|
| Consciousness math is unsolved science | HIGH | MEDIUM | Build infrastructure; real science plugs in via stubs |
| AI agents produce incorrect consciousness code | MEDIUM | HIGH | 90% confidence gates, human review every 8 hours, IIT axiom tests |
| Scope creep toward AGI ambitions | MEDIUM | HIGH | Strict 30-day MVP scope, circuit breakers, Phase A/B boundary |
| No researcher adoption | MEDIUM | MEDIUM | Research-friendly naming, plugin architecture, documentation package |
| GPU not available or insufficient | LOW | MEDIUM | MPS (Metal) for local dev, cloud GPU ($0.50-2/hr) for CUDA-specific Phase B work |
| Agent coordination failures | MEDIUM | MEDIUM | Structured handoff protocol, competency tests, rollback mechanism |
| Budget overrun | LOW | LOW | $1,000 hard cap, local model fallback, cost tracking dashboard |

---

## 16. Success Metrics

### Day 30 (Phase A Complete)

| Metric | Target | Confidence |
|---|---|---|
| Language compiles and runs | 20/25 example programs | 95% |
| Real Phi calculation working | Exact for ≤8 nodes, validated against IIT axioms | 90% |
| Consciousness state machine | 6 states, valid transitions | 95% |
| Memory system operational | All 4 types: store and recall functional | 90% |
| Validation suite | 300+ tests, 90%+ coverage | 90% |
| CLI tool | `compile`, `run`, `test`, `metrics` commands | 90% |
| Documentation | README, MANIFESTO, RESEARCHERS, API docs, tutorial | 85% |
| GitHub release | v0.1.0-alpha published | 90% |
| Budget | Under $1,000 total AI costs | 95% |

### 6 Months (Phase B Early)

| Metric | Target |
|---|---|
| Real Phi for large systems | Monte Carlo for 16+ nodes |
| One live sensory stream | Camera or microphone integrated |
| Basic dream consolidation | RL Memory Manager trained on simple tasks |
| Academic paper | Draft submitted to workshop/conference |
| University collaborations | 3+ active partnerships |

### 2 Years (Phase B Mature)

| Metric | Target |
|---|---|
| Multiple consciousness theories | IIT, GWT, AST implemented side by side |
| All sensory streams | Vision, audio, haptic integrated |
| Dream cycles | Producing measurable memory improvement |
| Multi-architecture backends | Mamba, SNN, GNN, Diffusion operational |
| RL-trained memory | PPO/GRPO policy outperforming heuristics |
| Community | 1000+ GitHub stars, active contributors |

---

## 17. Critical Path

```
TASK-001 → TASK-003 → TASK-004 → TASK-006 → TASK-011 → TASK-019
                                                            ↓
TASK-028 (Lexer) → TASK-030 (Parser) → TASK-032 (Codegen) → TASK-033 (Phi)
                                                                    ↓
                                              TASK-039 (Tests) → TASK-046 (Release)
```

**Longest path:** 12 tasks, ~25 working days. Fits within 30-day window with 5 days buffer.

**Parallel opportunities:**
- TASK-010 (Manifesto) can run any time (no dependencies)
- TASK-023 (Cost Tracking) can run any time
- TASK-007 and TASK-008 can run in parallel after TASK-004
- Phase 0.5 interface tasks (TASK-011–018) can partially parallelize
- Phase 3 consciousness tasks (033–038) can partially parallelize after TASK-032

---

## 18. What This Plan Does NOT Cover

These are explicitly out of scope for Phase A:

- Real sub-LLM delegation (RLM spawns are stubbed)
- RL policy training for memory management (uses heuristic rules)
- Live sensory hardware integration (interfaces only)
- Multi-architecture backend training (stubs for Mamba, SNN, GNN, Diffusion)
- Peer-reviewed consciousness validation
- Cross-system consciousness measurement
- True artificial consciousness (this may never be achievable)

These are future work for Phase B and beyond.

---

## 19. Design Decisions Log

| # | Decision | Rationale | Date |
|---|---|---|---|
| 1 | Interface Stability | Define ALL interfaces Day 1-2, lock them. Researchers need stable APIs. | Feb 2026 |
| 2 | Stub Everything | Every feature returns valid simplified data. Code runs immediately. | Feb 2026 |
| 3 | Plugin Architecture | Everything swappable via dependency injection. Research-friendly. | Feb 2026 |
| 4 | Research-Friendly Naming | Use neuroscience terms (not CS terms) in code. Eases collaboration. | Feb 2026 |
| 5 | Measurement First | Build measurement infrastructure before features. Can't improve what you can't measure. | Feb 2026 |
| 6 | Multi-Architecture | Different neural architectures for different brain functions. No one-size-fits-all. | Feb 2026 |
| 7 | RLM for Context | Recursive Language Model pattern for consciousness context management. | Feb 2026 |
| 8 | RL-Trained Memory | Reinforcement learning decides memory operations. Biological fidelity. | Feb 2026 |
| 9 | Transpile to Python | Phase A generates Python (not native binary). Faster iteration, PyTorch access. | Feb 2026 |
| 10 | 2-Agent + Orchestrator | Controlled development: AI Dev 1 builds, AI Test 2 validates, Orchestrator reviews. | Feb 2026 |

---

## 20. Approval & Lock-In

This document is the single source of truth for NeuroLang-Core development.

**Approved by:** _____________________ Date: _____

**Specification lock date:** Upon approval, all section references become immutable for Phase A. Changes require a version bump (v1.1+) and Orchestrator review.

**SHA-256 hash:** (Generated upon final approval and lock-in)

---

*End of Unified Master Plan — TASK-001 Complete*
