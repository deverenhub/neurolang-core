// Example 09: Focused Meditation State
// Single-pointed attention with elevated phi

consciousness MeditatingMind {
    workspace: global<tensor[256]>
    attention: selective<focus_points=1>
    memory: {
        working: buffer<3>
    }

    process meditate(focus_object: tensor) {
        self.state.transition_to(MEDITATING)

        // Narrow attention to single point
        self.attention.clear()
        self.attention.focus(focus_object, weight=1.0)

        // Measure integration (should be elevated)
        let phi = self.integrate(focus_object)

        // In meditation, phi should be higher
        // due to focused integration
        self.workspace.broadcast(
            tensor([phi, self.attention.focus_count])
        )

        self.state.transition_to(AWAKE)
    }
}
