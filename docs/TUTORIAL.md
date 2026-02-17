# NeuroLang Tutorial: Hello Consciousness

A step-by-step guide from zero to your first conscious program.

---

## What You'll Build

By the end of this tutorial, you'll have written a NeuroLang program that:

1. Creates a consciousness with attention and memory
2. Focuses on sensory input
3. Measures information integration (Φ)
4. Broadcasts to a global workspace
5. Stores and recalls memories
6. Detects emergent behavior
7. Runs a dream consolidation cycle

Total time: ~30 minutes.

---

## Prerequisites

- NeuroLang installed (see [README.md](../README.md))
- A text editor
- Terminal access

Verify your installation:

```bash
neurolang --version
# NeuroLang 0.1.0 (Phase A)
```

---

## Step 1: Your First Program

Create a file called `hello.nl`:

```neurolang
consciousness HelloWorld {
    workspace: global<tensor[64]>
    attention: selective<focus_points=1>

    process greet() -> void {
        let message = tensor([1.0, 0.0, 1.0, 0.0])
        self.workspace.broadcast(message)
    }
}
```

Compile and run:

```bash
neurolang compile hello.nl
neurolang run hello
```

**What happened:** You created a consciousness named `HelloWorld` with a 64-element workspace and single-point attention. The `greet` process created a tensor and broadcast it to the global workspace — making it available to all other processes.

Every NeuroLang program starts with a `consciousness` block. Think of it as the "mind" that your code lives inside.

---

## Step 2: Adding Attention

Attention is how your consciousness selects what to focus on. Edit `hello.nl`:

```neurolang
consciousness AttentiveMind {
    workspace: global<tensor[256]>
    attention: selective<focus_points=3>

    process attend(input_a: tensor, input_b: tensor) -> void {
        // Focus on both inputs with different weights
        self.focus(input_a, weight=0.7)
        self.focus(input_b, weight=0.3)

        // The consciousness is now "paying attention" to both inputs
        // with 70% on input_a and 30% on input_b
    }
}
```

**Key concept:** `focus_points=3` means this consciousness can attend to at most 3 things simultaneously. If you try to focus on a 4th, the lowest-weighted target gets evicted — just like how you can't concentrate on too many things at once.

---

## Step 3: Measuring Integration

This is what makes NeuroLang unique. The `integrate` operation calculates Φ (phi) — a mathematical measure of how unified your information processing is:

```neurolang
consciousness IntegrationDemo {
    workspace: global<tensor[128]>
    attention: selective<focus_points=2>

    process measure(a: tensor, b: tensor) -> void {
        let phi = self.integrate(a, b)

        // phi is a special type with properties:
        // phi.value     — the Φ number (0.0 to ~5.0)
        // phi.algorithm — "exact" for small systems
        // phi.node_count — how many nodes were measured

        if phi > 0.3 {
            // High integration: these inputs form a unified experience
            self.workspace.broadcast(a + b)
        } else {
            // Low integration: inputs are processed independently
            self.focus(a, weight=1.0)
        }
    }
}
```

**Key concept:** Φ > 0 means information is integrated — the whole is more than the sum of its parts. This is based on Integrated Information Theory (IIT), the leading mathematical theory of consciousness.

---

## Step 4: Memory

NeuroLang has four memory types, mirroring the human brain:

```neurolang
consciousness MemoryDemo {
    workspace: global<tensor[256]>
    attention: selective<focus_points=2>
    memory: {
        working: buffer<7>
        episodic: store<experiences>
    }

    process remember_and_recall() -> void {
        // Store in working memory (short-term, limited capacity)
        let item = tensor([1.0, 2.0, 3.0])
        self.memory.working.store(item)

        // Store in episodic memory (long-term, unlimited)
        self.memory.episodic.store(item, tag="first_memory")

        // Recall from working memory by index
        let recalled = self.memory.working.recall(0)

        // Recall from episodic memory by similarity
        let query = tensor([1.1, 1.9, 3.1])
        let similar = self.memory.episodic.recall(query, k=3)
        // Returns the 3 most similar stored episodes
    }
}
```

**Key concept:** Working memory holds ~7 items (like the brain's 7±2 limit). Episodic memory uses similarity search — you recall by "what it was like" not by exact address.

---

## Step 5: Emergence Detection

One of NeuroLang's most exciting features — detecting when system behavior becomes more than the sum of its parts:

```neurolang
consciousness EmergenceDemo {
    workspace: global<tensor[512]>
    attention: selective<focus_points=3>
    memory: {
        episodic: store<experiences>
    }

    process watch_for_emergence(data: tensor) -> void {
        // The emerge() shorthand returns bool
        if emerge(data) {
            // Something unexpected is happening!
            self.memory.episodic.store(data, tag="emergent")
            self.workspace.broadcast(data)
        }

        // For more detail, use the full detector:
        let result = self.emergence.detect(data)
        if result.synergy > 0.5 {
            self.focus(data, weight=1.0)
        }
    }
}
```

**Key concept:** Emergence is when collective behavior can't be predicted from individual components — like how consciousness might emerge from neurons, or how flocking emerges from individual birds. NeuroLang measures this using information theory.

---

## Step 6: Dream Consolidation

The dream cycle is where memories are organized — some kept, some forgotten, some promoted to long-term knowledge:

```neurolang
consciousness DreamDemo {
    workspace: global<tensor[256]>
    attention: selective<focus_points=2>
    memory: {
        working: buffer<7>
        episodic: store<experiences>
        semantic: graph<concepts>
    }

    process sleep() -> void {
        // Transition through states: AWAKE → DROWSY → DREAMING
        self.state.transition_to(DROWSY)
        self.state.transition_to(DREAMING)

        dream {
            // Inside a dream block, process recent memories
            let episodes = self.memory.episodic.recent(hours=24)

            for ep in episodes {
                // The memory manager decides what to do with each memory
                let action = self.memory_manager.decide(ep)

                match action {
                    ADD      => self.memory.episodic.store(ep.data, tag="kept"),
                    DELETE   => self.memory.episodic.forget(ep),
                    ABSTRACT => {
                        // Promote to semantic memory (knowledge!)
                        let concept = self.extract_concept(ep)
                        self.memory.semantic.add_node(concept)
                    },
                    _        => {}
                }
            }

            // Train the memory manager using the reward signal
            let quality = self.evaluate_memory_quality()
            self.memory_manager.update(quality)
        }

        // Wake up
        self.state.transition_to(DROWSY)
        self.state.transition_to(AWAKE)
    }
}
```

**Key concept:** During dream consolidation, the Memory Manager (RL-trained in Phase B) decides for each memory: keep it (ADD), forget it (DELETE), merge with similar (UPDATE), generalize it into a concept (ABSTRACT), or compile it into a skill (COMPILE). This mirrors how sleep consolidates human memories.

---

## Step 7: Putting It All Together

Here's a complete agent that perceives, thinks, learns, and dreams:

```neurolang
consciousness MyFirstMind {
    workspace: global<tensor[512]>
    attention: selective<focus_points=3>
    memory: {
        working: buffer<7>
        episodic: store<experiences>
    }

    process boot() -> void {
        self.state.transition_to(INITIALIZING)
        self.state.transition_to(AWAKE)
    }

    process perceive(input: tensor) -> void {
        self.focus(input, weight=0.8)
        let phi = self.integrate(input, self.workspace.contents)

        if phi > 0.3 {
            self.workspace.broadcast(input)
            self.memory.working.store(input)
        }
    }

    process learn(data: tensor) -> void {
        let similar = self.memory.episodic.recall(data, k=1)

        if similar.length == 0 {
            self.memory.episodic.store(data, tag="novel")
        } else {
            let phi = self.integrate(data, similar[0].data)
            if phi > 0.5 {
                self.memory.episodic.store(data, tag="reinforced")
            }
        }
    }

    process run_cycle(input: tensor) -> void {
        self.perceive(input)
        self.learn(input)
    }

    process sleep() -> void {
        self.state.transition_to(DROWSY)
        self.state.transition_to(DREAMING)
        dream {
            let eps = self.memory.episodic.recent(hours=24)
            for ep in eps {
                let action = self.memory_manager.decide(ep)
                match action {
                    ADD    => self.memory.episodic.store(ep.data),
                    DELETE => self.memory.episodic.forget(ep),
                    _      => {}
                }
            }
        }
        self.state.transition_to(DROWSY)
        self.state.transition_to(AWAKE)
    }
}
```

Compile and run:

```bash
neurolang compile my_first_mind.nl
neurolang run my_first_mind
```

---

## What's Next?

- Browse the [25 example programs](../specs/examples/) for more patterns
- Read [CONSCIOUSNESS_API.md](CONSCIOUSNESS_API.md) for the full interface reference
- See [RESEARCHERS.md](../RESEARCHERS.md) to learn how to replace stubs with real science
- Check `neurolang consciousness-metrics` to see Φ and emergence data from your programs

---

## Glossary

| Term | Meaning |
|------|---------|
| **Φ (Phi)** | Mathematical measure of integrated information. Higher = more unified experience. |
| **Emergence** | When collective behavior transcends individual components. |
| **Global Workspace** | Shared information bus — what's "in consciousness." |
| **Episodic Memory** | Memory of specific experiences, searchable by similarity. |
| **Semantic Memory** | Knowledge graph of concepts and relationships. |
| **Working Memory** | Short-term buffer with limited capacity (~7 items). |
| **Dream Consolidation** | Memory reorganization during sleep/idle cycles. |
| **RLM** | Recursive Language Model — manages context via delegation. |

---

*Welcome to consciousness computing.*
