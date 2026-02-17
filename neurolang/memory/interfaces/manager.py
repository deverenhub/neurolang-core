"""
Stub Memory Manager — Rule-Based Phase A Implementation

Uses simple heuristics to decide memory actions.
Phase B replaces this with PPO/GRPO-trained neural policy (Memory-R1).

TODO(RESEARCH): Replace with RL-trained memory manager.
Training framework: PPO or GRPO with ~152+ training episodes.
Reward: 30% recall accuracy + 20% storage efficiency +
        30% task performance + 20% novelty preservation.
"""

from neurolang.consciousness.interfaces.core import Episode, MemoryAction, MemoryManager


class StubMemoryManager(MemoryManager):
    """Rule-based memory decision agent."""

    def __init__(self) -> None:
        self._decision_count = 0
        self._reward_history: list[float] = []

    def decide(self, episode: Episode) -> MemoryAction:
        """Choose action using simple heuristics."""
        self._decision_count += 1

        # Rule 1: If accessed many times, it's important → KEEP
        if episode.access_count > 5:
            return MemoryAction.ADD

        # Rule 2: If very old and rarely accessed → DELETE
        import time
        age_hours = (time.time() - episode.timestamp) / 3600
        if age_hours > 48 and episode.access_count < 2:
            return MemoryAction.DELETE

        # Rule 3: If tagged as "emergent" → ABSTRACT to semantic memory
        if episode.tag == "emergent":
            return MemoryAction.ABSTRACT

        # Rule 4: If tagged as "routine" and accessed often → COMPILE to skill
        if episode.tag == "routine" and episode.access_count > 10:
            return MemoryAction.COMPILE

        # Default: keep it
        return MemoryAction.ADD

    def update(self, reward: float) -> None:
        """Store reward signal (Phase A: no-op learning)."""
        self._reward_history.append(reward)
        # TODO(RESEARCH): Update RL policy with this reward signal

    @property
    def decision_count(self) -> int:
        return self._decision_count

    @property
    def avg_reward(self) -> float:
        if not self._reward_history:
            return 0.0
        return sum(self._reward_history) / len(self._reward_history)
