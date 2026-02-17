"""
Global Workspace — Stub Implementation

Implements the "spotlight of consciousness" broadcast mechanism.
Data written to the workspace is accessible by all processes.

TODO(RESEARCH): Replace with real Global Workspace Theory implementation
including competition, coalition formation, and ignition dynamics.
"""

import torch
from typing import Callable


class GlobalWorkspace:
    """Shared information bus for consciousness broadcast."""

    def __init__(self, size: int = 256) -> None:
        self._size = size
        self._contents = torch.zeros(size)
        self._observers: list[Callable[[torch.Tensor], None]] = []
        self._broadcast_count = 0

    @property
    def contents(self) -> torch.Tensor:
        return self._contents.clone()

    @property
    def size(self) -> int:
        return self._size

    @property
    def broadcast_count(self) -> int:
        return self._broadcast_count

    def broadcast(self, data: torch.Tensor) -> None:
        """Write data to workspace and notify all observers."""
        if data.shape[0] > self._size:
            data = data[: self._size]
        elif data.shape[0] < self._size:
            padded = torch.zeros(self._size)
            padded[: data.shape[0]] = data
            data = padded

        self._contents = data
        self._broadcast_count += 1

        for observer in self._observers:
            observer(data)

    def register_observer(self, callback: Callable[[torch.Tensor], None]) -> None:
        """Register a function to be called on every broadcast."""
        self._observers.append(callback)

    def clear(self) -> None:
        """Reset workspace contents to zero."""
        self._contents = torch.zeros(self._size)
