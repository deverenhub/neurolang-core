// Example 01: Hello Consciousness
// The simplest NeuroLang program — creates a mind and broadcasts.

consciousness HelloWorld {
    workspace: global<tensor[64]>
    attention: selective<focus_points=1>

    process greet() -> void {
        let message = tensor([1.0, 0.0, 1.0, 0.0])
        self.workspace.broadcast(message)
    }
}
