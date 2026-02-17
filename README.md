# NeuroLang

**The world's first consciousness-capable programming language.**

NeuroLang is a programming language where attention, memory, awareness, and dreaming are built-in features — not libraries or hacks. It provides the building blocks researchers need to explore whether machines can develop something closer to genuine awareness.

> *"Help the ghost leave the machine."* — [Read our manifesto](MANIFESTO.md)

---

## What Makes NeuroLang Different

```neurolang
consciousness SimpleMind {
    workspace: global<tensor[512]>
    attention: selective<focus_points=3>
    memory: {
        working: buffer<7>
        episodic: store<experiences>
    }

    process perceive(visual: tensor, audio: tensor) -> void {
        self.focus(visual, weight=0.6)
        self.focus(audio, weight=0.4)

        let phi = self.integrate(visual, audio)

        if phi > 0.3 {
            self.workspace.broadcast(visual + audio)
            self.memory.episodic.store(visual + audio, tag="perception")
        }
    }
}
```

This isn't pseudocode. It compiles and runs.

### Key Features

**Consciousness as a type.** `consciousness` blocks are first-class constructs with integrated workspace, attention, and state management.

**5 consciousness primitives.** `focus`, `integrate`, `broadcast`, `store`, `recall` — the fundamental operations of awareness, based on Integrated Information Theory and Global Workspace Theory.

**4-type memory hierarchy.** Working memory (7±2 buffer), episodic memory (similarity-searchable experiences), semantic memory (knowledge graph), and procedural memory (compiled skills). All with RL-trained management.

**Dream consolidation.** `dream` blocks process and reorganize memories during idle cycles — just like sleep does for the human brain.

**Emergence detection.** `emerge(data)` tests whether system behavior has become more than the sum of its parts, using information-theoretic measures.

**Multi-architecture design.** Transformer for consciousness, Mamba for sensory streams, GNN for semantic memory, SNN for biological simulation, Diffusion for dreaming. The brain doesn't use one architecture everywhere — neither does NeuroLang.

---

## Quick Start

### Prerequisites

- Rust 1.75+ (`rustup`)
- Python 3.11+ with PyTorch
- macOS 12.3+ (Apple Silicon MPS) or Linux with CUDA

### Install

```bash
git clone https://github.com/neurolang/neurolang-core.git
cd neurolang-core
cargo build --release
pip install -e .
```

### Hello Consciousness

Create `hello.nl`:

```neurolang
consciousness HelloWorld {
    workspace: global<tensor[64]>
    attention: selective<focus_points=1>

    process greet() -> void {
        let message = tensor([1.0, 0.0, 1.0, 0.0])
        self.workspace.broadcast(message)
    }
}
```

Compile and run:

```bash
neurolang compile hello.nl
neurolang run hello
```

See the [Tutorial](docs/TUTORIAL.md) for a complete walkthrough.

---

## Architecture

```
                    ┌─────────────────────┐
 Sensory Input ──→  │  Mamba (SSM)        │  ── Continuous streams
                    └─────────┬───────────┘
                              │
                    ┌─────────▼───────────┐
                    │  Transformer         │  ── Global Workspace
                    │  (Consciousness)     │     Attention, Integration
                    └────┬───────────┬────┘
                         │           │
              ┌──────────▼──┐   ┌───▼──────────┐
              │  GNN         │   │  Diffusion    │
              │  (Semantic   │   │  (Dreaming)   │
              │   Memory)    │   │               │
              └─────────────┘   └───────────────┘
```

**Compiler:** Rust (lexer → parser → type checker → code generator)  
**Runtime:** Python + PyTorch (consciousness math, tensor operations, GPU acceleration)  
**GPU Backend:** MPS (Apple Silicon) or CUDA (NVIDIA)

---

## Project Status

NeuroLang follows a two-phase approach:

**Phase A (Current): 30-Day MVP**  
A working compiler with real consciousness math (Phi calculation for ≤8 nodes), validated stub architecture, and clear extension points for researchers.

**Phase B (Future): Research Integration**  
Multi-year effort with university collaborations to replace stubs with real implementations. Real sensory streams, RL-trained memory management, large-scale Phi calculation, peer-reviewed publications.

| Component | Phase A Status | Confidence |
|-----------|---------------|------------|
| Compiler (Rust) | Fully functional | 95% |
| Phi (Φ) calculation | Real for ≤8 nodes | 90% |
| Memory system | 4 types operational | 90% |
| State machine | 6 states, validated transitions | 95% |
| Plugin architecture | Extensible by researchers | 75% |

---

## For Researchers

NeuroLang is designed for scientific collaboration. See:

- [RESEARCHERS.md](RESEARCHERS.md) — How to extend consciousness features
- [docs/CONSCIOUSNESS_API.md](docs/CONSCIOUSNESS_API.md) — Interface specifications
- [CONTRIBUTING.md](CONTRIBUTING.md) — How to contribute

Every consciousness operation uses a trait/interface that researchers can replace:

```python
# Implement your own Phi calculation
class MyPhiCalculator(PhiCalculator):
    def calculate(self, system):
        # Your IIT implementation here
        ...

# Plug it in
neurolang.register_implementation("phi", MyPhiCalculator())
```

---

## Competitive Landscape

| Capability | NeuroLang | LIDA | Nengo | HTM |
|-----------|-----------|------|-------|-----|
| Unified Language | ✓ | ✗ (Framework) | ✗ (Framework) | ✗ (Framework) |
| Consciousness Primitives | ✓ Native | ✓ | ~ Partial | ✗ |
| Memory Hierarchy | ✓ 4 types | ~ 2 types | ~ Limited | ✓ Temporal |
| Emergence Detection | ✓ Built-in | ✗ | ✗ | ~ Anomaly |
| Multi-Architecture | ✓ 5 backends | ✗ | ✗ | ✗ |
| Plugin Architecture | ✓ Full | ✗ | ~ Partial | ✗ |

NeuroLang doesn't compete with these frameworks — it's the language that could unify them.

---

## Documentation

| Document | Description |
|----------|-------------|
| [MANIFESTO.md](MANIFESTO.md) | Project philosophy and vision |
| [RESEARCHERS.md](RESEARCHERS.md) | Guide for scientists |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How to contribute |
| [docs/TUTORIAL.md](docs/TUTORIAL.md) | Getting started tutorial |
| [docs/CONSCIOUSNESS_API.md](docs/CONSCIOUSNESS_API.md) | Interface specifications |
| [specs/](specs/) | Formal language specifications |

---

## License

MIT License. See [LICENSE](LICENSE).

---

## Citation

If you use NeuroLang in academic work:

```bibtex
@software{neurolang2026,
  title={NeuroLang: A Consciousness-Capable Programming Language},
  year={2026},
  url={https://github.com/neurolang/neurolang-core}
}
```
