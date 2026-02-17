"""Tests for NeuroLang consciousness runtime."""

import numpy as np
import torch
import pytest

from neurolang.consciousness.states.machine import ConsciousnessStateMachine
from neurolang.consciousness.interfaces.core import ConsciousnessState, MemoryAction
from neurolang.consciousness.math.phi import StubPhiCalculator
from neurolang.consciousness.workspace.global_workspace import GlobalWorkspace
from neurolang.memory.working.buffer import WorkingMemory
from neurolang.memory.episodic.store import EpisodicMemory
from neurolang.memory.interfaces.manager import StubMemoryManager


# ── State Machine Tests ────────────────────────────────────

class TestStateMachine:
    def test_initial_state(self):
        sm = ConsciousnessStateMachine()
        assert sm.state == ConsciousnessState.DORMANT

    def test_valid_boot_sequence(self):
        sm = ConsciousnessStateMachine()
        assert sm.transition_to(ConsciousnessState.INITIALIZING)
        assert sm.transition_to(ConsciousnessState.AWAKE)
        assert sm.state == ConsciousnessState.AWAKE

    def test_invalid_direct_awake(self):
        sm = ConsciousnessStateMachine()
        assert not sm.transition_to(ConsciousnessState.AWAKE)
        assert sm.state == ConsciousnessState.DORMANT

    def test_dream_cycle(self):
        sm = ConsciousnessStateMachine()
        sm.transition_to(ConsciousnessState.INITIALIZING)
        sm.transition_to(ConsciousnessState.AWAKE)
        sm.transition_to(ConsciousnessState.DROWSY)
        assert sm.transition_to(ConsciousnessState.DREAMING)
        assert sm.state == ConsciousnessState.DREAMING

    def test_cannot_dream_from_awake(self):
        sm = ConsciousnessStateMachine()
        sm.transition_to(ConsciousnessState.INITIALIZING)
        sm.transition_to(ConsciousnessState.AWAKE)
        assert not sm.transition_to(ConsciousnessState.DREAMING)

    def test_history_recorded(self):
        sm = ConsciousnessStateMachine()
        sm.transition_to(ConsciousnessState.INITIALIZING)
        sm.transition_to(ConsciousnessState.AWAKE)
        assert len(sm.history) == 2

    def test_phi_adjusts_per_state(self):
        sm = ConsciousnessStateMachine()
        assert sm.phi == 0.0
        sm.transition_to(ConsciousnessState.INITIALIZING)
        sm.transition_to(ConsciousnessState.AWAKE)
        assert sm.phi > 0.0
        sm.transition_to(ConsciousnessState.DROWSY)
        sm.transition_to(ConsciousnessState.DREAMING)
        assert 0.0 < sm.phi < 0.5

    def test_reset(self):
        sm = ConsciousnessStateMachine()
        sm.transition_to(ConsciousnessState.INITIALIZING)
        sm.reset()
        assert sm.state == ConsciousnessState.DORMANT
        assert sm.phi == 0.0


# ── Phi Calculator Tests ───────────────────────────────────

class TestPhiCalculator:
    def test_feedforward_near_zero(self):
        calc = StubPhiCalculator()
        # Feedforward: upper triangular (no feedback)
        tpm = np.array([[0, 1, 0], [0, 0, 1], [0, 0, 0]], dtype=float)
        state = np.array([1, 0, 0], dtype=float)
        result = calc.calculate(tpm, state)
        assert result.value < 0.1

    def test_recurrent_positive(self):
        calc = StubPhiCalculator()
        # Recurrent: bidirectional connections
        tpm = np.array([[0, 1, 1], [1, 0, 1], [1, 1, 0]], dtype=float)
        state = np.array([1, 0, 0], dtype=float)
        result = calc.calculate(tpm, state)
        assert result.value > 0.0

    def test_result_fields(self):
        calc = StubPhiCalculator()
        tpm = np.eye(3)
        state = np.ones(3)
        result = calc.calculate(tpm, state)
        assert result.node_count == 3
        assert result.algorithm == "stub"
        assert result.is_approximate is True
        assert result.computation_time_ms >= 0

    def test_supports_any_size(self):
        calc = StubPhiCalculator()
        assert calc.supports_size(4)
        assert calc.supports_size(100)


# ── Global Workspace Tests ─────────────────────────────────

class TestGlobalWorkspace:
    def test_broadcast(self):
        ws = GlobalWorkspace(size=64)
        data = torch.ones(64)
        ws.broadcast(data)
        assert torch.allclose(ws.contents, data)

    def test_broadcast_count(self):
        ws = GlobalWorkspace(size=32)
        assert ws.broadcast_count == 0
        ws.broadcast(torch.zeros(32))
        ws.broadcast(torch.ones(32))
        assert ws.broadcast_count == 2

    def test_observer_notified(self):
        ws = GlobalWorkspace(size=16)
        received = []
        ws.register_observer(lambda d: received.append(d))
        ws.broadcast(torch.ones(16))
        assert len(received) == 1

    def test_padding(self):
        ws = GlobalWorkspace(size=64)
        ws.broadcast(torch.ones(10))
        assert ws.contents.shape[0] == 64

    def test_truncation(self):
        ws = GlobalWorkspace(size=32)
        ws.broadcast(torch.ones(100))
        assert ws.contents.shape[0] == 32


# ── Working Memory Tests ───────────────────────────────────

class TestWorkingMemory:
    def test_capacity(self):
        wm = WorkingMemory(capacity=7)
        assert wm.capacity == 7
        assert wm.count == 0

    def test_store_and_recall(self):
        wm = WorkingMemory(capacity=7)
        data = torch.tensor([1.0, 2.0, 3.0])
        wm.store(data)
        recalled = wm.recall(0)
        assert recalled is not None
        assert torch.allclose(recalled, data)

    def test_eviction(self):
        wm = WorkingMemory(capacity=3)
        for i in range(5):
            wm.store(torch.tensor([float(i)]))
        assert wm.count == 3
        # Oldest (0, 1) should be evicted
        first = wm.recall(0)
        assert first is not None
        assert first.item() == 2.0

    def test_out_of_bounds(self):
        wm = WorkingMemory(capacity=3)
        assert wm.recall(0) is None
        assert wm.recall(99) is None


# ── Episodic Memory Tests ──────────────────────────────────

class TestEpisodicMemory:
    def test_store_and_count(self):
        em = EpisodicMemory()
        em.store(torch.randn(64), tag="test")
        assert em.count == 1

    def test_recall_by_similarity(self):
        em = EpisodicMemory()
        em.store(torch.tensor([1.0, 0.0, 0.0]), tag="a")
        em.store(torch.tensor([0.0, 1.0, 0.0]), tag="b")
        em.store(torch.tensor([0.9, 0.1, 0.0]), tag="c")
        results = em.recall(torch.tensor([1.0, 0.0, 0.0]), k=1)
        assert len(results) == 1
        assert results[0].tag in ("a", "c")  # Both are close

    def test_forget(self):
        em = EpisodicMemory()
        ep = em.store(torch.randn(32))
        assert em.count == 1
        em.forget(ep)
        assert em.count == 0

    def test_empty_recall(self):
        em = EpisodicMemory()
        results = em.recall(torch.randn(32), k=5)
        assert results == []


# ── Memory Manager Tests ───────────────────────────────────

class TestMemoryManager:
    def test_decide_returns_action(self):
        mm = StubMemoryManager()
        from neurolang.consciousness.interfaces.core import Episode
        ep = Episode(data=torch.randn(32), timestamp=__import__("time").time())
        action = mm.decide(ep)
        assert isinstance(action, MemoryAction)

    def test_update_reward(self):
        mm = StubMemoryManager()
        mm.update(0.8)
        mm.update(0.6)
        assert mm.avg_reward == pytest.approx(0.7)

    def test_high_access_count_kept(self):
        mm = StubMemoryManager()
        from neurolang.consciousness.interfaces.core import Episode
        ep = Episode(data=torch.randn(32), timestamp=__import__("time").time(), access_count=10)
        assert mm.decide(ep) == MemoryAction.ADD
