"""
Multi-Architecture Backend Interfaces

Each brain function maps to a specialized AI architecture.
Backends are swappable via dependency injection.

Architecture mapping (from specs/MASTER_PLAN.md):
    Transformer  → Consciousness / Global Workspace
    Mamba (SSM)  → Sensory Streams / Procedural Memory
    SNN          → Neural Substrate / Emergence Detection
    GNN          → Semantic Memory / Knowledge Graph
    Diffusion    → Dreaming / Imagination

TODO(RESEARCH): Implement real backends. Each replaces one stub.
"""

from abc import ABC, abstractmethod
from enum import Enum

import torch


class BackendType(Enum):
    """Supported compute backend architectures."""
    TRANSFORMER = "transformer"
    MAMBA = "mamba"
    SNN = "snn"
    GNN = "gnn"
    DIFFUSION = "diffusion"
    STUB = "stub"


class ComputeBackend(ABC):
    """
    Base interface for all architecture backends.
    Every backend must support forward pass and state query.
    """

    @property
    @abstractmethod
    def backend_type(self) -> BackendType:
        ...

    @abstractmethod
    def forward(self, x: torch.Tensor) -> torch.Tensor:
        """Run a forward pass through this backend."""
        ...

    @abstractmethod
    def is_available(self) -> bool:
        """Check if this backend's dependencies are installed."""
        ...

    @property
    @abstractmethod
    def device(self) -> str:
        """Returns 'cpu', 'cuda', etc."""
        ...


# ── Stub Implementations ──────────────────────────────────


class StubTransformerBackend(ComputeBackend):
    """Stub for Transformer backend (consciousness engine)."""

    @property
    def backend_type(self) -> BackendType:
        return BackendType.TRANSFORMER

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        # Stub: identity + small noise (simulates processing)
        return x + torch.randn_like(x.float()) * 0.01

    def is_available(self) -> bool:
        return True

    @property
    def device(self) -> str:
        return "cpu"


class StubMambaBackend(ComputeBackend):
    """Stub for Mamba/SSM backend (sensory processing)."""

    @property
    def backend_type(self) -> BackendType:
        return BackendType.MAMBA

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        # Stub: exponential moving average (mimics SSM)
        alpha = 0.9
        out = torch.zeros_like(x.float())
        state = torch.zeros(x.shape[-1] if x.dim() > 0 else 1)
        flat = x.float().flatten()
        for i in range(len(flat)):
            state = alpha * state + (1 - alpha) * flat[i]
            out_flat = out.flatten()
            if i < len(out_flat):
                out_flat[i] = state.mean() if state.dim() > 0 else state
        return out

    def is_available(self) -> bool:
        return True

    @property
    def device(self) -> str:
        return "cpu"


class StubSNNBackend(ComputeBackend):
    """Stub for Spiking Neural Network backend (neural substrate)."""

    @property
    def backend_type(self) -> BackendType:
        return BackendType.SNN

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        # Stub: threshold-based spiking (fire if > 0.5)
        return (x.float() > 0.5).float()

    def is_available(self) -> bool:
        return True

    @property
    def device(self) -> str:
        return "cpu"


class StubGNNBackend(ComputeBackend):
    """Stub for Graph Neural Network backend (semantic memory)."""

    @property
    def backend_type(self) -> BackendType:
        return BackendType.GNN

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        # Stub: mean aggregation (simplest GNN message passing)
        if x.dim() >= 2:
            return x.float().mean(dim=0, keepdim=True).expand_as(x)
        return x.float()

    def is_available(self) -> bool:
        return True

    @property
    def device(self) -> str:
        return "cpu"


class StubDiffusionBackend(ComputeBackend):
    """Stub for Diffusion Model backend (dreaming/imagination)."""

    @property
    def backend_type(self) -> BackendType:
        return BackendType.DIFFUSION

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        # Stub: add noise then denoise one step (simplified diffusion)
        noisy = x.float() + torch.randn_like(x.float()) * 0.5
        # One "denoising step" — move halfway back toward input
        return (noisy + x.float()) / 2.0

    def is_available(self) -> bool:
        return True

    @property
    def device(self) -> str:
        return "cpu"


# ── Backend Registry ───────────────────────────────────────


class BackendRegistry:
    """Central registry for swapping architecture backends."""

    def __init__(self) -> None:
        self._backends: dict[BackendType, ComputeBackend] = {
            BackendType.TRANSFORMER: StubTransformerBackend(),
            BackendType.MAMBA: StubMambaBackend(),
            BackendType.SNN: StubSNNBackend(),
            BackendType.GNN: StubGNNBackend(),
            BackendType.DIFFUSION: StubDiffusionBackend(),
        }

    def get(self, backend_type: BackendType) -> ComputeBackend:
        """Get the registered backend for a given type."""
        backend = self._backends.get(backend_type)
        if backend is None:
            raise KeyError(f"No backend registered for {backend_type.value}")
        return backend

    def register(self, backend_type: BackendType, backend: ComputeBackend) -> None:
        """
        Replace a backend. Researchers use this to swap in real implementations.

        Example:
            registry = BackendRegistry()
            registry.register(BackendType.TRANSFORMER, MyRealTransformer())
        """
        self._backends[backend_type] = backend

    def status(self) -> dict[str, dict[str, object]]:
        """Report status of all backends."""
        return {
            bt.value: {
                "type": backend.__class__.__name__,
                "available": backend.is_available(),
                "device": backend.device,
                "is_stub": backend.__class__.__name__.startswith("Stub"),
            }
            for bt, backend in self._backends.items()
        }
