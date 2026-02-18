// Example 10: Skill Compilation via Procedural Memory
// Repeated patterns get compiled into reusable skills

consciousness LearningAgent {
    workspace: global<tensor[512]>
    memory: {
        working: buffer<7>
        episodic: store<experiences>
        procedural: skills<compiled>
    }

    process practice(task: tensor, repetitions: int) {
        for i in 0..repetitions {
            let result = self.attempt(task)
            let episode = self.create_episode(result, tags=["practice"])

            self.memory.episodic.store(episode)

            // After enough repetitions, RL manager compiles to skill
            let action = self.memory_manager.decide(episode)
            if action == COMPILE {
                let skill = self.compile_skill(episode)
                self.memory.procedural.register(skill)
            }
        }
    }

    process execute_skill(name: string) -> tensor {
        return self.memory.procedural.invoke(name)
    }
}
