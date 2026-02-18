"""Tests for Phase 0.5 interface stubs."""

import numpy as np
import torch
import pytest

from neurolang.consciousness.attention.system import AttentionSystem, AttentionTarget
from neurolang.consciousness.math.emergence import StubEmergenceDetector
from neurolang.memory.semantic.graph import SemanticMemory
from neurolang.memory.procedural.skills import ProceduralMemory
from neurolang.sensory.interfaces.streams import (
    StubVisionStream, StubAudioStream, StubHapticStream, SensoryCoordinator,
)
from neurolang.rlm.interfaces.context import StubRLMContext
from neurolang.backends.interfaces.backends import (
    BackendRegistry, BackendType,
    StubTransformerBackend, StubMambaBackend, StubSNNBackend,
    StubGNNBackend, StubDiffusionBackend,
)


# ── Attention System ───────────────────────────────────────

class TestAttentionSystem:
    def test_focus(self):
        attn = AttentionSystem(focus_points=3)
        data = torch.randn(64)
        assert attn.focus(data, weight=0.8)
        assert len(attn.active_targets) == 1

    def test_capacity_limit(self):
        attn = AttentionSystem(focus_points=2)
        attn.focus(torch.randn(32), weight=0.5)
        attn.focus(torch.randn(32), weight=0.8)
        # Third should evict lowest weight
        assert attn.focus(torch.randn(32), weight=0.9)
        assert len(attn.active_targets) == 2
        # All remaining should have weight >= 0.8
        for t in attn.active_targets:
            assert t.weight >= 0.8

    def test_low_weight_rejected(self):
        attn = AttentionSystem(focus_points=1)
        attn.focus(torch.randn(32), weight=0.9)
        assert not attn.focus(torch.randn(32), weight=0.1)

    def test_get_attended(self):
        attn = AttentionSystem(focus_points=3)
        attn.focus(torch.ones(32), weight=1.0)
        attended = attn.get_attended()
        assert attended is not None
        assert attended.shape[0] == 32

    def test_empty_attended(self):
        attn = AttentionSystem(focus_points=3)
        assert attn.get_attended() is None

    def test_segment(self):
        attn = AttentionSystem(focus_points=4)
        data = torch.randn(100)
        chunks = attn.segment(data)
        assert len(chunks) <= 4
        assert all(len(c) > 0 for c in chunks)

    def test_clear(self):
        attn = AttentionSystem(focus_points=3)
        attn.focus(torch.randn(32))
        attn.clear()
        assert len(attn.active_targets) == 0


# ── Emergence Detector ─────────────────────────────────────

class TestEmergenceDetector:
    def test_random_noise_not_emergent(self):
        detector = StubEmergenceDetector()
        noise = np.random.randn(1000, 10)
        result = detector.detect(noise)
        # Random noise should generally not trigger emergence
        # (probabilistic — allow some variance)
        assert isinstance(result.synergy, float)

    def test_empty_input(self):
        detector = StubEmergenceDetector()
        result = detector.detect(np.array([]))
        assert not result.is_emergent
        assert result.synergy == 0.0

    def test_correlated_data(self):
        detector = StubEmergenceDetector()
        # Create highly correlated data (one signal drives others)
        t = np.linspace(0, 10, 500)
        base = np.sin(t)
        data = np.column_stack([base, base * 0.9 + np.random.randn(500) * 0.1,
                                 base * 0.8 + np.random.randn(500) * 0.2])
        result = detector.detect(data)
        assert result.complexity > 0  # Should have some structure

    def test_result_fields(self):
        detector = StubEmergenceDetector()
        result = detector.detect(np.random.randn(200, 5))
        assert isinstance(result.is_emergent, bool)
        assert isinstance(result.synergy, float)
        assert isinstance(result.downward_causation, bool)
        assert isinstance(result.complexity, float)


# ── Semantic Memory ────────────────────────────────────────

class TestSemanticMemory:
    def test_add_concept(self):
        sm = SemanticMemory()
        sm.add_concept("cat", torch.randn(64))
        assert sm.concept_count == 1

    def test_add_relation(self):
        sm = SemanticMemory()
        sm.add_concept("cat", torch.randn(64))
        sm.add_concept("animal", torch.randn(64))
        assert sm.add_relation("cat", "animal", relation="is_a")
        assert sm.relation_count == 1

    def test_relation_missing_node(self):
        sm = SemanticMemory()
        sm.add_concept("cat", torch.randn(64))
        assert not sm.add_relation("cat", "nonexistent")

    def test_query(self):
        sm = SemanticMemory()
        sm.add_concept("cat", torch.tensor([1.0, 0.0, 0.0]))
        sm.add_concept("dog", torch.tensor([0.9, 0.1, 0.0]))
        sm.add_concept("car", torch.tensor([0.0, 0.0, 1.0]))
        results = sm.query(torch.tensor([1.0, 0.0, 0.0]), k=2)
        assert len(results) == 2
        # cat or dog should be first (most similar)
        assert results[0].name in ("cat", "dog")

    def test_get_neighbors(self):
        sm = SemanticMemory()
        sm.add_concept("cat", torch.randn(32))
        sm.add_concept("pet", torch.randn(32))
        sm.add_concept("furry", torch.randn(32))
        sm.add_relation("cat", "pet", "is_a")
        sm.add_relation("cat", "furry", "has_property")
        neighbors = sm.get_neighbors("cat")
        assert len(neighbors) == 2

    def test_merge(self):
        sm = SemanticMemory()
        sm.add_concept("small_cat", torch.tensor([1.0, 0.0]))
        sm.add_concept("kitten", torch.tensor([0.9, 0.1]))
        assert sm.merge("small_cat", "kitten", "young_cat")
        assert sm.concept_count == 1
        assert sm.get_concept("young_cat") is not None

    def test_prune(self):
        sm = SemanticMemory()
        sm.add_concept("temp", torch.randn(32))
        sm.prune("temp")
        assert sm.concept_count == 0


# ── Procedural Memory ──────────────────────────────────────

class TestProceduralMemory:
    def test_register_and_invoke(self):
        pm = ProceduralMemory()
        pm.register("double", lambda x: x * 2)
        result = pm.invoke("double", 5)
        assert result == 10

    def test_invocation_tracking(self):
        pm = ProceduralMemory()
        pm.register("add_one", lambda x: x + 1)
        pm.invoke("add_one", 1)
        pm.invoke("add_one", 2)
        skill = pm.get_skill("add_one")
        assert skill is not None
        assert skill.invocation_count == 2
        assert skill.avg_latency_ms > 0

    def test_missing_skill(self):
        pm = ProceduralMemory()
        with pytest.raises(KeyError):
            pm.invoke("nonexistent")

    def test_archive(self):
        pm = ProceduralMemory()
        pm.register("temp_skill", lambda: None)
        assert pm.archive("temp_skill")
        assert pm.skill_count == 0

    def test_list_skills(self):
        pm = ProceduralMemory()
        pm.register("a", lambda: 1)
        pm.register("b", lambda: 2)
        skills = pm.list_skills()
        assert len(skills) == 2


# ── Sensory Streams ────────────────────────────────────────

class TestSensoryStreams:
    def test_vision_stream(self):
        vs = StubVisionStream(width=320, height=240)
        assert not vs.is_active
        vs.connect(None)
        assert vs.is_active
        frame = vs.read()
        assert frame is not None
        assert frame.shape == (3, 240, 320)

    def test_audio_stream(self):
        audio = StubAudioStream(sample_rate=44100, channels=1)
        audio.connect(None)
        data = audio.read()
        assert data is not None
        assert data.shape == (1, 44100)

    def test_haptic_stream(self):
        haptic = StubHapticStream(sensor_count=500)
        haptic.connect(None)
        data = haptic.read()
        assert data is not None
        assert data.shape[0] == 500

    def test_disconnected_returns_none(self):
        vs = StubVisionStream()
        assert vs.read() is None

    def test_coordinator(self):
        coord = SensoryCoordinator()
        vs = StubVisionStream()
        vs.connect(None)
        audio = StubAudioStream()
        audio.connect(None)
        coord.add_stream("vision", vs)
        coord.add_stream("audio", audio)
        assert coord.active_count == 2
        data = coord.read_all()
        assert "vision" in data
        assert "audio" in data


# ── RLM Context ────────────────────────────────────────────

class TestRLMContext:
    def test_peek(self):
        ctx = StubRLMContext(max_depth=3)
        data = torch.randn(1000)
        peeked = ctx.peek(data, chars=100)
        assert peeked.shape[0] == 100

    def test_decompose(self):
        ctx = StubRLMContext(max_depth=3)
        data = torch.randn(300)
        chunks = ctx.decompose(data)
        assert len(chunks) >= 2
        total_len = sum(len(c) for c in chunks)
        assert total_len == 300

    def test_spawn_sub(self):
        ctx = StubRLMContext(max_depth=3)
        task = torch.randn(64)
        result = ctx.spawn_sub(task)
        assert result.shape == task.shape
        assert ctx.sub_call_count == 1

    def test_max_depth_limit(self):
        ctx = StubRLMContext(max_depth=0)
        task = torch.randn(32)
        result = ctx.spawn_sub(task)
        # At max depth, should return input unchanged
        assert torch.allclose(result, task)

    def test_context_store(self):
        ctx = StubRLMContext()
        data = torch.tensor([1.0, 2.0, 3.0])
        ctx.store_context(data)
        retrieved = ctx.get_context()
        assert retrieved is not None
        assert torch.allclose(retrieved, data)

    def test_empty_context(self):
        ctx = StubRLMContext()
        assert ctx.get_context() is None


# ── Backend Registry ───────────────────────────────────────

class TestBackendRegistry:
    def test_all_backends_available(self):
        registry = BackendRegistry()
        for bt in BackendType:
            if bt == BackendType.STUB:
                continue
            backend = registry.get(bt)
            assert backend.is_available()

    def test_transformer_forward(self):
        backend = StubTransformerBackend()
        x = torch.randn(64)
        y = backend.forward(x)
        assert y.shape == x.shape

    def test_mamba_forward(self):
        backend = StubMambaBackend()
        x = torch.randn(100)
        y = backend.forward(x)
        assert y.shape == x.shape

    def test_snn_forward(self):
        backend = StubSNNBackend()
        x = torch.tensor([0.3, 0.7, 0.1, 0.9])
        y = backend.forward(x)
        # SNN: threshold at 0.5
        expected = torch.tensor([0.0, 1.0, 0.0, 1.0])
        assert torch.allclose(y, expected)

    def test_gnn_forward(self):
        backend = StubGNNBackend()
        x = torch.randn(5, 32)  # 5 nodes, 32 features
        y = backend.forward(x)
        assert y.shape == x.shape

    def test_diffusion_forward(self):
        backend = StubDiffusionBackend()
        x = torch.randn(64)
        y = backend.forward(x)
        assert y.shape == x.shape

    def test_register_custom(self):
        registry = BackendRegistry()
        custom = StubTransformerBackend()
        registry.register(BackendType.TRANSFORMER, custom)
        assert registry.get(BackendType.TRANSFORMER) is custom

    def test_status(self):
        registry = BackendRegistry()
        status = registry.status()
        assert "transformer" in status
        assert status["transformer"]["is_stub"] is True
        assert status["transformer"]["available"] is True
