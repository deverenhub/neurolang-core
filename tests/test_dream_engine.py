"""Tests for dream engine."""

import pytest
from neurolang.consciousness.dream.engine import StubDreamEngine, DreamCycleResult
from neurolang.consciousness.interfaces.core import Episode


def make_episode(importance: float = 0.5, access: int = 1, tag: str | None = None) -> Episode:
    import torch
    return Episode(
        data=torch.zeros(8),
        timestamp=0.0,
        tag=tag,
        access_count=access,
        importance=importance,
    )


class TestDreamEngine:
    def test_lifecycle(self):
        engine = StubDreamEngine()
        assert not engine.is_dreaming()
        cycle_id = engine.begin_cycle()
        assert engine.is_dreaming()
        assert cycle_id == 1

        episodes = [make_episode(0.8), make_episode(0.1), make_episode(0.5)]
        result = engine.consolidate(episodes)
        assert result.episodes_reviewed == 3
        assert result.episodes_kept >= 1
        assert result.episodes_deleted >= 1

        engine.end_cycle()
        assert not engine.is_dreaming()

    def test_no_double_start(self):
        engine = StubDreamEngine()
        engine.begin_cycle()
        with pytest.raises(RuntimeError):
            engine.begin_cycle()

    def test_consolidate_requires_active_cycle(self):
        engine = StubDreamEngine()
        with pytest.raises(RuntimeError):
            engine.consolidate([make_episode()])

    def test_high_importance_kept(self):
        engine = StubDreamEngine()
        engine.begin_cycle()
        episodes = [make_episode(importance=0.9) for _ in range(10)]
        result = engine.consolidate(episodes)
        assert result.episodes_kept == 10

    def test_low_importance_deleted(self):
        engine = StubDreamEngine()
        engine.begin_cycle()
        episodes = [make_episode(importance=0.1) for _ in range(10)]
        result = engine.consolidate(episodes)
        assert result.episodes_deleted == 10

    def test_frequent_compiled(self):
        engine = StubDreamEngine()
        engine.begin_cycle()
        episodes = [make_episode(importance=0.5, access=10) for _ in range(5)]
        result = engine.consolidate(episodes)
        assert result.skills_compiled == 5

    def test_generate_dream_content(self):
        engine = StubDreamEngine()
        episodes = [make_episode() for _ in range(3)]
        generated = engine.generate_dream_content(episodes)
        assert len(generated) == 3  # Stub returns unchanged

    def test_cycle_ids_increment(self):
        engine = StubDreamEngine()
        id1 = engine.begin_cycle()
        engine.end_cycle()
        id2 = engine.begin_cycle()
        engine.end_cycle()
        assert id2 == id1 + 1
