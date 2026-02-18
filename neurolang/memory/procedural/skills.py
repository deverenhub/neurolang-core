"""
Procedural Memory — Phase A Implementation

Registry of compiled skills (callable routines).
When the RL memory manager decides to COMPILE an episode,
the repeated pattern becomes a reusable skill here.

TODO(RESEARCH): Replace with neurally-compiled skill functions
that optimize through repeated execution (motor learning analogy).
"""

import time
from typing import Callable, Any
from dataclasses import dataclass, field


@dataclass
class Skill:
    """A compiled, reusable procedure."""
    name: str
    callable: Callable[..., Any]
    description: str = ""
    invocation_count: int = 0
    total_time_ms: float = 0.0
    created_at: float = field(default_factory=time.time)

    @property
    def avg_latency_ms(self) -> float:
        if self.invocation_count == 0:
            return 0.0
        return self.total_time_ms / self.invocation_count


class ProceduralMemory:
    """Registry of compiled skills."""

    def __init__(self) -> None:
        self._skills: dict[str, Skill] = {}

    @property
    def skill_count(self) -> int:
        return len(self._skills)

    def register(self, name: str, fn: Callable[..., Any], description: str = "") -> Skill:
        """Register a new skill or overwrite an existing one."""
        skill = Skill(name=name, callable=fn, description=description)
        self._skills[name] = skill
        return skill

    def invoke(self, name: str, *args: Any, **kwargs: Any) -> Any:
        """Execute a skill by name. Tracks invocation count and latency."""
        skill = self._skills.get(name)
        if skill is None:
            raise KeyError(f"Skill not found: {name}")

        start = time.perf_counter()
        result = skill.callable(*args, **kwargs)
        elapsed_ms = (time.perf_counter() - start) * 1000

        skill.invocation_count += 1
        skill.total_time_ms += elapsed_ms

        return result

    def get_skill(self, name: str) -> Skill | None:
        """Retrieve skill metadata."""
        return self._skills.get(name)

    def list_skills(self) -> list[Skill]:
        """List all registered skills."""
        return list(self._skills.values())

    def optimize(self, name: str) -> bool:
        """
        Stub: Mark a skill for optimization.

        TODO(RESEARCH): Implement actual skill optimization —
        e.g., JIT compilation, pruning, or distillation of
        the skill's computation graph.
        """
        return name in self._skills

    def archive(self, name: str) -> bool:
        """Remove a skill from active registry."""
        return self._skills.pop(name, None) is not None

    def clear(self) -> None:
        """Clear all skills."""
        self._skills.clear()
