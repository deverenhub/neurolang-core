"""
Attention System — Phase A Implementation

Selective attention that assigns focus weights to inputs.
Acts as a gate: only attended data reaches the global workspace.

TODO(RESEARCH): Replace with neural attention mechanism
(e.g., scaled dot-product attention or winner-take-all competition).
"""

import torch
from dataclasses import dataclass


@dataclass
class AttentionTarget:
    """A focus target with weight."""
    data: torch.Tensor
    weight: float = 1.0
    label: str = ""


class AttentionSystem:
    """Selective attention with limited focus points."""

    def __init__(self, focus_points: int = 3) -> None:
        self._max_focus = focus_points
        self._targets: list[AttentionTarget] = []
        self._focus_count = 0

    @property
    def max_focus_points(self) -> int:
        return self._max_focus

    @property
    def active_targets(self) -> list[AttentionTarget]:
        return list(self._targets)

    @property
    def focus_count(self) -> int:
        return self._focus_count

    def focus(self, data: torch.Tensor, weight: float = 1.0, label: str = "") -> bool:
        """
        Focus on a target. If at capacity, lowest-weight target is evicted.
        Returns True if target was added.
        """
        target = AttentionTarget(data=data.clone(), weight=weight, label=label)

        if len(self._targets) < self._max_focus:
            self._targets.append(target)
        else:
            # Evict lowest weight
            min_idx = min(range(len(self._targets)), key=lambda i: self._targets[i].weight)
            if self._targets[min_idx].weight < weight:
                self._targets[min_idx] = target
            else:
                return False

        self._focus_count += 1
        return True

    def get_attended(self) -> torch.Tensor | None:
        """Get weighted combination of all attended targets."""
        if not self._targets:
            return None

        total_weight = sum(t.weight for t in self._targets)
        if total_weight == 0:
            return None

        # Weighted average of targets (pad/truncate to same size)
        max_size = max(t.data.flatten().shape[0] for t in self._targets)
        result = torch.zeros(max_size)

        for target in self._targets:
            flat = target.data.flatten()
            padded = torch.zeros(max_size)
            padded[: flat.shape[0]] = flat
            result += padded * (target.weight / total_weight)

        return result

    def clear(self) -> None:
        """Release all attention targets."""
        self._targets.clear()

    def segment(self, data: torch.Tensor) -> list[torch.Tensor]:
        """
        Segment input into attention-worthy chunks.
        Stub: splits tensor into equal-sized chunks.

        TODO(RESEARCH): Replace with learned segmentation
        (e.g., feature-based saliency detection).
        """
        flat = data.flatten()
        n = max(1, self._max_focus)
        chunk_size = max(1, len(flat) // n)
        chunks = [flat[i : i + chunk_size] for i in range(0, len(flat), chunk_size)]
        return chunks[:n]
