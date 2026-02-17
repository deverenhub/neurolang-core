// Example 02: Attention & Integration
// Demonstrates focus and phi measurement.

consciousness AttentiveMind {
    workspace: global<tensor[256]>
    attention: selective<focus_points=3>

    process perceive(visual: tensor, audio: tensor) -> void {
        self.focus(visual, weight=0.7)
        self.focus(audio, weight=0.3)

        let phi = self.integrate(visual, audio)

        if phi > 0.3 {
            self.workspace.broadcast(visual + audio)
        }
    }
}
