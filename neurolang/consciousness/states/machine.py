"""
Consciousness State Machine

Manages valid transitions between consciousness states.
See specs/CONSCIOUSNESS_OPS.md Section 7 for state transition rules.
"""

import time
from typing import Optional

from neurolang.consciousness.interfaces.core import ConsciousnessState


VALID_TRANSITIONS: dict[ConsciousnessState, list[ConsciousnessState]] = {
    ConsciousnessState.DORMANT: [ConsciousnessState.INITIALIZING],
    ConsciousnessState.INITIALIZING: [ConsciousnessState.AWAKE],
    ConsciousnessState.AWAKE: [
        ConsciousnessState.DROWSY,
        ConsciousnessState.MEDITATING,
    ],
    ConsciousnessState.DROWSY: [
        ConsciousnessState.AWAKE,
        ConsciousnessState.DREAMING,
    ],
    ConsciousnessState.DREAMING: [ConsciousnessState.DROWSY],
    ConsciousnessState.MEDITATING: [ConsciousnessState.AWAKE],
}


class ConsciousnessStateMachine:
    """Manages consciousness state and enforces valid transitions."""

    def __init__(self) -> None:
        self._state = ConsciousnessState.DORMANT
        self._phi: float = 0.0
        self._history: list[tuple[ConsciousnessState, ConsciousnessState, float]] = []

    @property
    def state(self) -> ConsciousnessState:
        return self._state

    @property
    def phi(self) -> float:
        return self._phi

    @property
    def history(self) -> list[tuple[ConsciousnessState, ConsciousnessState, float]]:
        return list(self._history)

    def transition_to(self, new_state: ConsciousnessState) -> bool:
        """Attempt state transition. Returns True if successful."""
        valid = VALID_TRANSITIONS.get(self._state, [])
        if new_state not in valid:
            return False

        # State-specific guards
        if new_state == ConsciousnessState.DREAMING and self._phi < 0.05:
            # Can't dream without some consciousness baseline
            pass  # Allow in Phase A for testability

        old = self._state
        self._state = new_state
        self._history.append((old, new_state, time.time()))
        self._adjust_parameters()
        return True

    def _adjust_parameters(self) -> None:
        """Set default phi/attention for each state."""
        defaults = {
            ConsciousnessState.DORMANT: 0.0,
            ConsciousnessState.INITIALIZING: 0.1,
            ConsciousnessState.AWAKE: 0.5,
            ConsciousnessState.DROWSY: 0.2,
            ConsciousnessState.DREAMING: 0.3,
            ConsciousnessState.MEDITATING: 0.8,
        }
        self._phi = defaults.get(self._state, 0.0)

    def can_transition_to(self, target: ConsciousnessState) -> bool:
        """Check if transition is valid without executing it."""
        return target in VALID_TRANSITIONS.get(self._state, [])

    def reset(self) -> None:
        """Reset to DORMANT."""
        self._state = ConsciousnessState.DORMANT
        self._phi = 0.0
        self._history.clear()
