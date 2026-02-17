# NeuroLang Consciousness API Reference

Complete interface specifications for all consciousness, memory, sensory, and RLM components. Researchers implement these interfaces to replace stubs with real science.

---

## Interface Index

| Interface | Module | Purpose |
|-----------|--------|---------|
| `ConsciousnessCore` | `consciousness.interfaces` | Core consciousness operations |
| `PhiCalculator` | `consciousness.interfaces` | Integrated information calculation |
| `EmergenceDetector` | `consciousness.interfaces` | Emergence detection |
| `DreamEngine` | `consciousness.interfaces` | Dream cycle content generation |
| `GlobalWorkspace` | `consciousness.workspace` | Broadcast bus |
| `AttentionSystem` | `consciousness.attention` | Selective attention |
| `ConsciousnessStateMachine` | `consciousness.states` | State management |
| `MemoryManager` | `memory.interfaces` | RL-trained memory decisions |
| `WorkingMemory` | `memory.working` | Short-term buffer |
| `EpisodicMemory` | `memory.episodic` | Experience storage |
| `SemanticMemory` | `memory.semantic` | Knowledge graph |
| `ProceduralMemory` | `memory.procedural` | Compiled skills |
| `SensoryStream` | `sensory.interfaces` | Sensory data pipeline |
| `RLMContext` | `rlm.interfaces` | Recursive context management |
| `ComputeBackend` | `backends.interfaces` | Architecture backend |
| `ResearchModule` | `research.interfaces` | Research plugin |

---

## ConsciousnessCore

The primary interface that ties all consciousness components together.

```python
class ConsciousnessCore(ABC):
    """Core consciousness operations."""

    @abstractmethod
    def integrate(self, *data: torch.Tensor) -> PhiResult:
        """Calculate integrated information across inputs.
        
        Args:
            *data: Two or more tensors to measure integration across.
            
        Returns:
            PhiResult with value (float), node_count, algorithm, 
            computation_time_ms, is_approximate.
        """

    @abstractmethod
    def broadcast(self, data: torch.Tensor) -> None:
        """Push data to global workspace, making it available to all processes.
        
        Args:
            data: Tensor to broadcast. Padded/truncated to workspace size.
        """

    @abstractmethod
    def focus(self, target: torch.Tensor, weight: float = 1.0) -> None:
        """Direct selective attention to target data.
        
        Args:
            target: Data to attend to.
            weight: Attention strength 0.0–1.0.
        """
```

---

## PhiCalculator

Replaceable Phi (Φ) implementation. This is the most common extension point.

```python
class PhiCalculator(ABC):
    """Integrated information calculator."""

    @abstractmethod
    def calculate(self, transition_matrix: np.ndarray, 
                  state: np.ndarray) -> PhiResult:
        """Calculate Phi for a given system.
        
        Args:
            transition_matrix: System's transition probability matrix (n×n).
            state: Current system state vector (n,).
            
        Returns:
            PhiResult(value, node_count, algorithm, computation_time_ms, 
                      is_approximate)
                      
        Must satisfy IIT axioms:
            - Phi < 0.01 for feedforward systems
            - Phi > 0.1 for recurrent systems
            - Phi(integrated) > Phi(separated)
            - Spatial invariance within 0.01
        """

    @abstractmethod
    def supports_size(self, n: int) -> bool:
        """Return True if this calculator handles n-node systems."""
```

### PhiResult

```python
@dataclass
class PhiResult:
    value: float              # Φ value (0.0 to ~5.0)
    node_count: int           # Number of nodes in system
    algorithm: str            # "exact", "montecarlo", "meanfield", etc.
    computation_time_ms: float
    is_approximate: bool
```

---

## EmergenceDetector

```python
class EmergenceDetector(ABC):
    """Detects emergent patterns in system behavior."""

    @abstractmethod
    def detect(self, time_series: np.ndarray, 
               window_size: int = 100) -> EmergenceResult:
        """Analyze time series for emergent behavior.
        
        Args:
            time_series: Shape (timesteps, features).
            window_size: Analysis window.
            
        Returns:
            EmergenceResult with is_emergent, synergy, downward_causation,
            complexity, transition_point.
            
        Must satisfy:
            - Random noise → is_emergent = False
            - Game of Life gliders → is_emergent = True
            - Phase transitions → transition_point detected ±50 steps
        """
```

### EmergenceResult

```python
@dataclass
class EmergenceResult:
    is_emergent: bool         # Primary detection result
    synergy: float            # Synergistic information (0.0–1.0)
    downward_causation: bool  # Whether macro affects micro
    complexity: float         # Complexity measure
    transition_point: int | None  # Timestep of phase transition
```

---

## MemoryManager

RL-trained memory decision agent.

```python
class MemoryManager(ABC):
    """Decides memory operations for each experience."""

    @abstractmethod
    def decide(self, episode: Episode) -> MemoryAction:
        """Choose an action for this episode.
        
        Args:
            episode: Experience to evaluate.
            
        Returns:
            One of: ADD, UPDATE, DELETE, NOOP, ABSTRACT, COMPILE
        """

    @abstractmethod
    def update(self, reward: float) -> None:
        """Update decision policy using reward signal.
        
        Args:
            reward: Quality score 0.0–1.0 from evaluate_memory_quality().
        """

class MemoryAction(Enum):
    ADD = "ADD"
    UPDATE = "UPDATE"
    DELETE = "DELETE"
    NOOP = "NOOP"
    ABSTRACT = "ABSTRACT"
    COMPILE = "COMPILE"
```

---

## Memory Interfaces

### WorkingMemory

```python
class WorkingMemory(ABC):
    capacity: int

    @abstractmethod
    def store(self, data: torch.Tensor) -> None:
        """Add item. Evicts oldest if at capacity."""

    @abstractmethod
    def recall(self, index: int) -> torch.Tensor:
        """Retrieve by position (0-based)."""

    @abstractmethod
    def clear(self) -> None:
        """Empty all items."""

    @property
    @abstractmethod
    def items(self) -> list[torch.Tensor]: ...

    @property
    @abstractmethod
    def is_full(self) -> bool: ...
```

### EpisodicMemory

```python
class EpisodicMemory(ABC):

    @abstractmethod
    def store(self, data: torch.Tensor, tag: str | None = None) -> None:
        """Store experience with optional tag."""

    @abstractmethod
    def recall(self, query: torch.Tensor, k: int = 5) -> list[Episode]:
        """Retrieve top-k similar episodes."""

    @abstractmethod
    def recent(self, hours: float = 24.0) -> list[Episode]:
        """Get episodes from last N hours."""

    @abstractmethod
    def forget(self, episode: Episode) -> None:
        """Remove episode."""

    @abstractmethod
    def merge(self, episode: Episode) -> None:
        """Merge with most similar existing episode."""

    @property
    @abstractmethod
    def count(self) -> int: ...
```

### SemanticMemory

```python
class SemanticMemory(ABC):

    @abstractmethod
    def add_node(self, concept: Concept) -> None:
        """Add concept to knowledge graph."""

    @abstractmethod
    def add_edge(self, source: Concept, target: Concept, 
                 relation: str) -> None:
        """Create named relationship between concepts."""

    @abstractmethod
    def query(self, pattern: str) -> list[Concept]:
        """Find concepts matching pattern."""

    @abstractmethod
    def neighbors(self, concept: Concept, depth: int = 1) -> list[Concept]:
        """Get connected concepts up to depth."""

    @abstractmethod
    def prune(self, threshold: float) -> int:
        """Remove low-weight edges. Returns count removed."""

    @property
    @abstractmethod
    def node_count(self) -> int: ...
```

### ProceduralMemory

```python
class ProceduralMemory(ABC):

    @abstractmethod
    def register(self, skill: Skill) -> None:
        """Register compiled skill."""

    @abstractmethod
    def invoke(self, name: str, args: list) -> torch.Tensor:
        """Execute skill by name."""

    @abstractmethod
    def list(self) -> list[str]:
        """List all registered skill names."""

    @abstractmethod
    def archive(self, name: str) -> None:
        """Deactivate without deleting."""
```

---

## SensoryStream

```python
class SensoryStream(ABC):

    @abstractmethod
    def connect(self, source) -> None:
        """Connect to data source (camera, mic, file, etc.)."""

    @abstractmethod
    def read(self) -> torch.Tensor | None:
        """Read current frame. Returns None if not connected."""

    @abstractmethod
    def read_batch(self, n: int) -> torch.Tensor | None:
        """Read N frames stacked."""

    @property
    @abstractmethod
    def is_active(self) -> bool: ...

    @property
    @abstractmethod
    def format(self) -> str: ...

    @property
    @abstractmethod
    def rate(self) -> float: ...
```

---

## RLMContext

```python
class RLMContext(ABC):

    @abstractmethod
    def peek(self, data: torch.Tensor, chars: int = 1000) -> torch.Tensor:
        """Inspect slice of context without loading fully."""

    @abstractmethod
    def decompose(self, data: torch.Tensor) -> list[torch.Tensor]:
        """Break problem into sub-problems."""

    @abstractmethod
    def spawn_sub(self, task: torch.Tensor) -> torch.Tensor:
        """Delegate sub-problem to fresh processing context."""

    @property
    @abstractmethod
    def depth(self) -> int: ...

    @property
    @abstractmethod
    def max_depth(self) -> int: ...
```

---

## ComputeBackend

For registering custom neural architecture backends.

```python
class ComputeBackend(ABC):

    @abstractmethod
    def forward(self, input: torch.Tensor) -> torch.Tensor:
        """Process input through this architecture."""

    @abstractmethod
    def name(self) -> str:
        """Backend identifier: 'transformer', 'mamba', 'snn', 'gnn', 'diffusion'"""

    @abstractmethod
    def supports_streaming(self) -> bool:
        """Whether this backend handles continuous streams efficiently."""
```

---

## ResearchModule

Plugin interface for adding experimental features.

```python
class ResearchModule(ABC):

    @abstractmethod
    def name(self) -> str:
        """Module identifier."""

    @abstractmethod
    def initialize(self, consciousness) -> None:
        """Called when module is registered with a consciousness."""

    @abstractmethod
    def on_broadcast(self, data: torch.Tensor) -> None:
        """Called when data is broadcast to workspace. For observation/logging."""

    @abstractmethod
    def metrics(self) -> dict:
        """Return current metrics for this module."""
```

---

## Data Types

### Episode

```python
@dataclass
class Episode:
    data: torch.Tensor
    timestamp: float
    tag: str | None
    embedding: torch.Tensor
    access_count: int
```

### Concept

```python
@dataclass
class Concept:
    name: str
    embedding: torch.Tensor
    weight: float = 1.0
```

### Skill

```python
@dataclass
class Skill:
    name: str
    callable: Callable
    invocation_count: int = 0
    avg_latency_ms: float = 0.0
```

---

## Registration

```python
import neurolang

# Register implementations
neurolang.register("phi", YourPhiCalculator())
neurolang.register("emergence", YourEmergenceDetector())
neurolang.register("memory_manager", YourMemoryManager())
neurolang.register("vision_stream", YourVisionStream())
neurolang.register("backend.transformer", YourTransformerBackend())

# Or via config file
neurolang.load_config("config.yaml")
```
