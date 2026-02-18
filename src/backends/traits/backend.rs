/// ComputeBackend Trait — Multi-Architecture Support
///
/// Mirrors: neurolang/backends/interfaces/backends.py
///
/// Architecture mapping:
///   Transformer  → Consciousness / Global Workspace
///   Mamba (SSM)  → Sensory Streams
///   SNN          → Neural Substrate / Emergence
///   GNN          → Semantic Memory
///   Diffusion    → Dreaming / Imagination

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BackendType {
    Transformer,
    Mamba,
    SNN,
    GNN,
    Diffusion,
    Stub,
}

impl std::fmt::Display for BackendType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BackendType::Transformer => write!(f, "transformer"),
            BackendType::Mamba => write!(f, "mamba"),
            BackendType::SNN => write!(f, "snn"),
            BackendType::GNN => write!(f, "gnn"),
            BackendType::Diffusion => write!(f, "diffusion"),
            BackendType::Stub => write!(f, "stub"),
        }
    }
}

/// Core trait for all compute backends.
pub trait ComputeBackendTrait {
    /// Which architecture this backend implements.
    fn backend_type(&self) -> BackendType;

    /// Run a forward pass.
    fn forward(&self, input: &[f64]) -> Vec<f64>;

    /// Check if backend's dependencies are available.
    fn is_available(&self) -> bool;

    /// Device string: "cpu", "cuda:0", etc.
    fn device(&self) -> &str;
}

/// Status report for a backend.
#[derive(Debug, Clone)]
pub struct BackendStatus {
    pub backend_type: BackendType,
    pub impl_name: String,
    pub available: bool,
    pub device: String,
    pub is_stub: bool,
}

// ── Research Plugin Trait ──────────────────────────────────

/// ResearchModule — Interface for consciousness researchers to plug in
/// their own implementations without modifying core NeuroLang code.
///
/// Mirrors: neurolang/consciousness/interfaces/core.py (abstract pattern)
///
/// Usage:
///   1. Implement ResearchModule for your experiment
///   2. Register with the runtime via `register_module()`
///   3. Your module receives consciousness events and can override behaviors
pub trait ResearchModule {
    /// Human-readable name of this research module.
    fn name(&self) -> &str;

    /// Version string.
    fn version(&self) -> &str;

    /// Called when the module is registered. Set up resources.
    fn on_register(&mut self) -> Result<(), String>;

    /// Called each consciousness cycle (~10Hz). Main processing hook.
    fn on_cycle(&mut self, workspace_state: &[f64]) -> Option<Vec<f64>>;

    /// Called when Φ is calculated. Can override the value.
    fn on_phi_calculated(&self, phi: f64) -> f64 {
        phi // Default: pass through
    }

    /// Called when emergence is detected.
    fn on_emergence(&self, _synergy: f64, _complexity: f64) {
        // Default: no-op
    }

    /// Called during dream consolidation. Can inject processing.
    fn on_dream_cycle(&mut self, _memories: &[Vec<f64>]) -> Vec<Vec<f64>> {
        vec![] // Default: no additional processing
    }

    /// Called when the module is unregistered. Clean up resources.
    fn on_unregister(&mut self) {
        // Default: no-op
    }
}

// ── Module Registry ───────────────────────────────────────

/// Registry holding all active research modules.
pub struct ModuleRegistry {
    modules: Vec<Box<dyn ResearchModule>>,
}

impl ModuleRegistry {
    pub fn new() -> Self {
        Self { modules: Vec::new() }
    }

    pub fn register(&mut self, mut module: Box<dyn ResearchModule>) -> Result<(), String> {
        module.on_register()?;
        self.modules.push(module);
        Ok(())
    }

    pub fn notify_cycle(&mut self, workspace: &[f64]) -> Vec<Vec<f64>> {
        let mut results = Vec::new();
        for module in &mut self.modules {
            if let Some(output) = module.on_cycle(workspace) {
                results.push(output);
            }
        }
        results
    }

    pub fn adjust_phi(&self, phi: f64) -> f64 {
        let mut adjusted = phi;
        for module in &self.modules {
            adjusted = module.on_phi_calculated(adjusted);
        }
        adjusted
    }

    pub fn module_count(&self) -> usize {
        self.modules.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestModule {
        registered: bool,
    }

    impl TestModule {
        fn new() -> Self { Self { registered: false } }
    }

    impl ResearchModule for TestModule {
        fn name(&self) -> &str { "test_module" }
        fn version(&self) -> &str { "0.1.0" }
        fn on_register(&mut self) -> Result<(), String> {
            self.registered = true;
            Ok(())
        }
        fn on_cycle(&mut self, workspace: &[f64]) -> Option<Vec<f64>> {
            // Double all values
            Some(workspace.iter().map(|v| v * 2.0).collect())
        }
        fn on_phi_calculated(&self, phi: f64) -> f64 {
            phi * 1.1 // Boost by 10%
        }
    }

    #[test]
    fn test_registry() {
        let mut reg = ModuleRegistry::new();
        reg.register(Box::new(TestModule::new())).unwrap();
        assert_eq!(reg.module_count(), 1);
    }

    #[test]
    fn test_cycle_notification() {
        let mut reg = ModuleRegistry::new();
        reg.register(Box::new(TestModule::new())).unwrap();
        let results = reg.notify_cycle(&[1.0, 2.0, 3.0]);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0], vec![2.0, 4.0, 6.0]);
    }

    #[test]
    fn test_phi_adjustment() {
        let mut reg = ModuleRegistry::new();
        reg.register(Box::new(TestModule::new())).unwrap();
        let adjusted = reg.adjust_phi(1.0);
        assert!((adjusted - 1.1).abs() < 0.001);
    }
}
