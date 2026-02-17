"""
Stub Phi Calculator — Phase A Implementation

Returns simplified phi values based on basic heuristics.
Replace with real IIT calculation in Phase B.

TODO(RESEARCH): Replace with real IIT 3.0 partition enumeration.
Target: exact MIP calculation for systems ≤8 nodes.
"""

import time

import numpy as np

from neurolang.consciousness.interfaces.core import PhiCalculator, PhiResult


def _research_replaceable(cls):
    """Marker decorator: this class should be replaced by researchers."""
    cls._is_research_replaceable = True
    return cls


@_research_replaceable
class StubPhiCalculator(PhiCalculator):
    """Stub implementation returning approximate phi based on matrix properties."""

    def calculate(
        self, transition_matrix: np.ndarray, state: np.ndarray
    ) -> PhiResult:
        start = time.perf_counter()
        n = transition_matrix.shape[0]

        # Heuristic: phi correlates with connectivity
        # Feedforward → low phi, Recurrent → higher phi
        off_diagonal = transition_matrix - np.diag(np.diag(transition_matrix))
        connectivity = np.count_nonzero(off_diagonal) / max(n * (n - 1), 1)

        # Check for feedback (recurrence)
        has_feedback = False
        for i in range(n):
            for j in range(i + 1, n):
                if transition_matrix[i, j] > 0 and transition_matrix[j, i] > 0:
                    has_feedback = True
                    break

        if not has_feedback:
            phi_value = connectivity * 0.01  # Near-zero for feedforward
        else:
            phi_value = connectivity * 2.0  # Scale with connectivity

        elapsed_ms = (time.perf_counter() - start) * 1000

        return PhiResult(
            value=max(0.0, phi_value),
            node_count=n,
            algorithm="stub",
            computation_time_ms=elapsed_ms,
            is_approximate=True,
        )

    def supports_size(self, n: int) -> bool:
        return True  # Stub handles any size
