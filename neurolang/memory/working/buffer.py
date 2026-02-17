"""
Working Memory — Phase A Implementation

Fixed-capacity buffer (7±2 items) with FIFO eviction.

TODO(RESEARCH): Replace with capacity-limited attentional buffer
with decay, interference, and rehearsal mechanisms.
"""

import torch
from collections import deque


class WorkingMemory:
    """Short-term memory buffer with limited capacity."""

    def __init__(self, capacity: int = 7) -> None:
        self._capacity = capacity
        self._buffer: deque[torch.Tensor] = deque(maxlen=capacity)

    @property
    def capacity(self) -> int:
        return self._capacity

    @property
    def count(self) -> int:
        return len(self._buffer)

    @property
    def is_full(self) -> bool:
        return len(self._buffer) >= self._capacity

    def store(self, data: torch.Tensor) -> bool:
        """Store item. Evicts oldest if at capacity. Returns True if stored."""
        self._buffer.append(data.clone())
        return True

    def recall(self, index: int) -> torch.Tensor | None:
        """Recall item by index."""
        if 0 <= index < len(self._buffer):
            return self._buffer[index].clone()
        return None

    def get_all(self) -> list[torch.Tensor]:
        """Return all items in working memory."""
        return [t.clone() for t in self._buffer]

    def clear(self) -> None:
        """Clear all items."""
        self._buffer.clear()
