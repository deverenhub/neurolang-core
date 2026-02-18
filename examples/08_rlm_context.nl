// Example 08: RLM Context Management
// Processes massive context by recursive delegation

consciousness ContextProcessor {
    workspace: global<tensor[1024]>
    context: rlm<python_repl> {
        max_depth: 4
        sub_agents: parallel
        context_store: mamba
    }

    process think(problem: tensor) -> tensor {
        // Store full problem in external context (not in prompt)
        self.context.store(problem)

        // Peek at overview
        let overview = self.context.peek(problem, chars=500)

        // Decide how to decompose
        let chunks = self.context.decompose(problem)

        // Delegate to sub-agents in parallel
        let results = parallel for chunk in chunks {
            self.context.spawn_sub(chunk)
        }

        // Integrate results
        let solution = self.integrate(results)
        self.workspace.broadcast(solution)
        return solution
    }
}
