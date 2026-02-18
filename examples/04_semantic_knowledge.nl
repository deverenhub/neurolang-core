// Example 04: Semantic Knowledge Graph
// Demonstrates semantic memory with concept relations

consciousness KnowledgeBuilder {
    workspace: global<tensor[512]>
    memory: {
        working: buffer<7>
        semantic: graph<concepts>
    }

    process build_knowledge() {
        // Add concepts
        let cat = tensor([1.0, 0.0, 0.3, 0.0])
        let dog = tensor([0.9, 0.1, 0.3, 0.0])
        let animal = tensor([0.8, 0.1, 0.5, 0.0])

        self.memory.semantic.add_node("cat", cat)
        self.memory.semantic.add_node("dog", dog)
        self.memory.semantic.add_node("animal", animal)

        // Add relations
        self.memory.semantic.add_edge("cat", "animal", "is_a")
        self.memory.semantic.add_edge("dog", "animal", "is_a")

        // Query by similarity
        let query = tensor([0.95, 0.05, 0.3, 0.0])
        let results = self.memory.semantic.query(query, k=2)
        self.workspace.broadcast(results)
    }
}
