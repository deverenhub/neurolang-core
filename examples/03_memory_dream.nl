// Example 03: Memory & Dream Cycle
// Store memories, then consolidate during a dream.

consciousness DreamingMind {
    workspace: global<tensor[256]>
    attention: selective<focus_points=2>
    memory: {
        working: buffer<7>
        episodic: store<experiences>
    }

    process learn(data: tensor) -> void {
        self.memory.working.store(data)
        self.memory.episodic.store(data, tag="learned")
    }

    process sleep() -> void {
        self.state.transition_to(DROWSY)
        self.state.transition_to(DREAMING)

        dream {
            let episodes = self.memory.episodic.recent(hours=24)
            for ep in episodes {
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
