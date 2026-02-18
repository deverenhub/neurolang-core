"""
NeuroLang Consciousness Interfaces

Abstract base classes defining the contracts for all consciousness operations.
Researchers replace stub implementations by subclassing these interfaces.

See docs/CONSCIOUSNESS_API.md for full documentation.
"""

from abc import ABC, abstractmethod
from dataclasses import dataclass
from enum import Enum
from typing import Callable

import numpy as np
import torch


# ── Data Classes ───────────────────────────────────────────


@dataclass
class PhiResult:
    """Result of a Phi (Φ) calculation."""

    value: float  # Φ value (0.0 to ~5.0)
    node_count: int
    algorithm: str  # "exact", "montecarlo", "stub", etc.
    computation_time_ms: float
    is_approximate: bool


@dataclass
class EmergenceResult:
    """Result of emergence detection."""

    is_emergent: bool
    synergy: float  # 0.0–1.0
    downward_causation: bool
    complexity: float
    transition_point: int | None


@dataclass
class Episode:
    """A stored experience in episodic memory."""

    data: torch.Tensor
    timestamp: float
    tag: str | None = None
    embedding: torch.Tensor | None = None
    importance: float = 0.5
    access_count: int = 0


@dataclass
class Concept:
    """A node in the semantic knowledge graph."""

    name: str
    embedding: torch.Tensor
    weight: float = 1.0


@dataclass
class Skill:
    """A compiled procedure in procedural memory."""

    name: str
    callable: Callable
    invocation_count: int = 0
    avg_latency_ms: float = 0.0


class MemoryAction(Enum):
    """Actions the RL Memory Manager can take."""

    ADD = "ADD"
    UPDATE = "UPDATE"
    DELETE = "DELETE"
    NOOP = "NOOP"
    ABSTRACT = "ABSTRACT"
    COMPILE = "COMPILE"


class ConsciousnessState(Enum):
    """Valid consciousness states."""

    DORMANT = "DORMANT"
    INITIALIZING = "INITIALIZING"
    AWAKE = "AWAKE"
    DROWSY = "DROWSY"
    DREAMING = "DREAMING"
    MEDITATING = "MEDITATING"


# ── Abstract Interfaces ───────────────────────────────────


class PhiCalculator(ABC):
    """Integrated information calculator. Replace with real IIT implementation."""

    @abstractmethod
    def calculate(
        self, transition_matrix: np.ndarray, state: np.ndarray
    ) -> PhiResult:
        """Calculate Φ for a system."""
        ...

    @abstractmethod
    def supports_size(self, n: int) -> bool:
        """Return True if this calculator handles n-node systems."""
        ...


class EmergenceDetector(ABC):
    """Detects emergent patterns in system behavior."""

    @abstractmethod
    def detect(
        self, time_series: np.ndarray, window_size: int = 100
    ) -> EmergenceResult:
        """Analyze time series for emergent behavior."""
        ...


class MemoryManager(ABC):
    """RL-trained memory decision agent."""

    @abstractmethod
    def decide(self, episode: Episode) -> MemoryAction:
        """Choose an action for this episode."""
        ...

    @abstractmethod
    def update(self, reward: float) -> None:
        """Update decision policy using reward signal."""
        ...


class DreamEngine(ABC):
    """Generates dream content during consolidation cycles."""

    @abstractmethod
    def generate_dream_content(self, episodes: list[Episode]) -> torch.Tensor:
        """Generate novel content from memory replay."""
        ...


class SensoryStream(ABC):
    """Sensory data pipeline."""

    @abstractmethod
    def connect(self, source: object) -> None:
        """Connect to data source."""
        ...

    @abstractmethod
    def read(self) -> torch.Tensor | None:
        """Read current frame."""
        ...

    @property
    @abstractmethod
    def is_active(self) -> bool:
        ...


class RLMContext(ABC):
    """Recursive Language Model context manager."""

    @abstractmethod
    def peek(self, data: torch.Tensor, chars: int = 1000) -> torch.Tensor:
        """Inspect slice of context."""
        ...

    @abstractmethod
    def decompose(self, data: torch.Tensor) -> list[torch.Tensor]:
        """Break problem into sub-problems."""
        ...

    @abstractmethod
    def spawn_sub(self, task: torch.Tensor) -> torch.Tensor:
        """Delegate sub-problem to fresh context."""
        ...

    @property
    @abstractmethod
    def depth(self) -> int:
        ...

    @property
    @abstractmethod
    def max_depth(self) -> int:
        ...
