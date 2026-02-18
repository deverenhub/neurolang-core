// Example 05: Recursive Scene Analysis
// Uses RLM-style recursive decomposition

consciousness SceneAnalyzer {
    workspace: global<tensor[1024]>
    attention: selective<focus_points=4>
    context: rlm<python_repl> {
        max_depth: 3
        sub_agents: parallel
    }

    recursive process analyze(input: tensor, depth: int = 0) -> tensor {
        if depth > 3 { return self.base_process(input) }

        // Decompose into attention-worthy segments
        let parts = self.attention.segment(input)

        // Recursively analyze each part
        let results = parallel for part in parts {
            self.analyze(part, depth + 1)
        }

        // Integrate in global workspace
        let integrated = self.integrate(results)

        // Check for emergence at this level
        if emerge(integrated) {
            self.memory.episodic.store(integrated, tag="emergent")
        }

        return integrated
    }
}
