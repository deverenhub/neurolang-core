# NeuroLang for Researchers

A guide for neuroscientists, cognitive scientists, and consciousness researchers who want to extend NeuroLang with real implementations.

---

## How NeuroLang Is Structured for Research

NeuroLang uses a **plugin architecture** where every consciousness feature is defined by a trait (interface) with a swappable implementation. Phase A ships with stubs — valid but simplified implementations. Your job as a researcher is to replace stubs with real science.

```
┌──────────────────────────────────────────────────┐
│  NeuroLang Program (.nl file)                     │
│  consciousness MyExperiment { ... }               │
├──────────────────────────────────────────────────┤
│  Compiler (Rust) — you don't need to touch this   │
├──────────────────────────────────────────────────┤
│  Runtime Interfaces (traits) — stable contracts    │
├──────────────────────────────────────────────────┤
│  YOUR IMPLEMENTATION HERE                         │
│  Replace stubs with real consciousness math        │
├──────────────────────────────────────────────────┤
│  Hardware (CPU / MPS / CUDA)                       │
└──────────────────────────────────────────────────┘
```

**You work at the implementation layer.** You don't need to understand the Rust compiler, the parser, or the type system. You need to understand the Python interfaces and implement them with real science.

---

## What You Can Replace

### 1. Phi (Φ) Calculation

**Current:** Exact calculation for ≤8 nodes using simplified IIT 3.0.  
**Opportunity:** Scale to larger systems, implement IIT 4.0, add alternative measures.

```python
from neurolang.consciousness.interfaces import PhiCalculator

class YourPhiCalculator(PhiCalculator):
    def calculate(self, transition_matrix, state):
        """
        Args:
            transition_matrix: np.ndarray — system's transition probabilities
            state: np.ndarray — current system state

        Returns:
            PhiResult with value, node_count, algorithm, computation_time_ms
        """
        # Your implementation here
        ...

# Register
neurolang.register("phi", YourPhiCalculator())
```

**Validation:** Your implementation must pass the IIT axiom tests:
- Φ < 0.01 for feedforward systems
- Φ > 0.1 for recurrent systems
- Φ(integrated) > Φ(separated)
- Spatial invariance: Φ₁ ≈ Φ₂ for permuted systems

Run: `pytest validation/test_phi.py --impl=yours`

### 2. Emergence Detection

**Current:** Three-factor detection (synergistic info, downward causation, complexity).  
**Opportunity:** Implement causal emergence measures, computational mechanics, other frameworks.

```python
from neurolang.consciousness.interfaces import EmergenceDetector

class YourEmergenceDetector(EmergenceDetector):
    def detect(self, time_series, window_size=100):
        """
        Returns:
            EmergenceResult with is_emergent, synergy, downward_causation,
            complexity, transition_point
        """
        ...
```

### 3. Memory Management

**Current:** Rule-based heuristic (ADD/UPDATE/DELETE/NOOP/ABSTRACT/COMPILE).  
**Opportunity:** Train RL agents using PPO/GRPO (Memory-R1 approach), implement learned consolidation.

```python
from neurolang.memory.interfaces import MemoryManager

class YourMemoryManager(MemoryManager):
    def decide(self, episode):
        """Choose action for this episode."""
        ...

    def update(self, reward):
        """Update policy using reward signal."""
        ...
```

### 4. Sensory Processing

**Current:** Stub streams returning random tensors.  
**Opportunity:** Connect real cameras, microphones, tactile sensors. Implement feature extraction, attention-gated processing.

```python
from neurolang.sensory.interfaces import SensoryStream

class YourVisionStream(SensoryStream):
    def connect(self, source):
        """Connect to a camera or video file."""
        ...

    def read(self):
        """Return current frame as tensor."""
        ...
```

### 5. Dream Generation

**Current:** No-op during dream blocks.  
**Opportunity:** Implement diffusion-based memory recombination, implement GAN-based dream content generation, study consolidation dynamics.

```python
from neurolang.consciousness.interfaces import DreamEngine

class YourDreamEngine(DreamEngine):
    def generate_dream_content(self, episodes):
        """Generate novel content from memory replay."""
        ...
```

---

## Setting Up a Research Environment

```bash
# Clone and install
git clone https://github.com/neurolang/neurolang-core.git
cd neurolang-core
pip install -e ".[research]"  # Includes Jupyter, matplotlib, extra analysis tools

# Launch research environment
jupyter lab
```

### Project Structure for Your Research

```
my-consciousness-experiment/
├── implementations/
│   ├── my_phi.py           # Your Phi implementation
│   └── my_emergence.py     # Your emergence detector
├── experiments/
│   ├── experiment_1.nl     # NeuroLang programs for your experiment
│   └── analysis.ipynb      # Jupyter analysis notebook
├── data/
│   └── results/
├── config.yaml             # Register your implementations
└── paper/
    └── draft.tex
```

### Configuration

```yaml
# config.yaml
implementations:
  phi: implementations.my_phi.MyPhiCalculator
  emergence: implementations.my_emergence.MyEmergenceDetector
  memory_manager: null  # Use default stub

experiment:
  name: "IIT 4.0 vs 3.0 comparison"
  programs:
    - experiments/experiment_1.nl
  metrics:
    - phi_value
    - computation_time_ms
    - emergence_detected
```

---

## Validation Framework

Before your implementation can replace a stub, it must pass the validation suite:

```bash
# Validate your Phi implementation
pytest validation/test_phi.py --impl=my_phi.MyPhiCalculator -v

# Validate emergence detection
pytest validation/test_emergence.py --impl=my_emergence.MyEmergenceDetector -v

# Run full validation
pytest validation/ --impl-config=config.yaml -v

# Performance benchmarks
pytest benchmarks/ --impl-config=config.yaml --benchmark
```

**Passing validation means:**
- Mathematical properties hold (IIT axioms, emergence axioms)
- Performance meets targets (Phi ≤8 nodes < 100ms, recall < 50ms)
- No regressions on existing test programs
- Interface contract fully satisfied

---

## Research Collaboration

We actively seek university partnerships. If you're interested:

1. **Use NeuroLang in your research.** Write experiments, publish results.
2. **Contribute implementations.** Replace stubs with validated science.
3. **Propose extensions.** New consciousness types, new operations, new architectures.
4. **Co-author papers.** Joint publications on consciousness computing.

Contact: [research@neurolang.org] (placeholder)

---

## Citing NeuroLang

```bibtex
@software{neurolang2026,
  title={NeuroLang: A Consciousness-Capable Programming Language},
  year={2026},
  url={https://github.com/neurolang/neurolang-core}
}
```

---

## FAQ for Researchers

**Q: Do I need to know Rust?**  
A: No. The compiler is Rust but all implementation interfaces are Python. You only work in Python.

**Q: Is this real consciousness?**  
A: No. Phase A implements consciousness *tools* — mathematical measures, architectural patterns. Whether these tools can produce genuine awareness is the research question NeuroLang exists to help answer.

**Q: How does this compare to PyPhi?**  
A: PyPhi calculates Phi for small systems. NeuroLang uses Phi as one component within a full programming language that also includes attention, memory, emergence, and dream consolidation. You could use PyPhi as your Phi implementation inside NeuroLang.

**Q: Can I use my own neural architecture?**  
A: Yes. The multi-architecture backend system allows you to register custom backends (Transformer, Mamba, SNN, GNN, Diffusion, or anything else that implements the `ComputeBackend` trait).
