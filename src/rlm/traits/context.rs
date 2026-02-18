/// RLM Context Manager Trait
///
/// Mirrors: neurolang/rlm/interfaces/context.py
/// See specs/RLM_SPEC.md
///
/// The RLM pattern: instead of stuffing everything into a context window,
/// the model treats its input as a variable it can programmatically
/// inspect, decompose, and recursively process.

pub trait RLMContextTrait {
    /// Inspect a slice of context without consuming it.
    fn peek(&self, data: &[f64], chars: usize) -> Vec<f64>;

    /// Decompose a problem into sub-problems.
    fn decompose(&self, data: &[f64]) -> Vec<Vec<f64>>;

    /// Delegate a sub-problem to a fresh sub-context.
    fn spawn_sub(&mut self, task: &[f64]) -> Vec<f64>;

    /// Store data in the external context variable.
    fn store_context(&mut self, data: Vec<f64>);

    /// Retrieve the stored context.
    fn get_context(&self) -> Option<&[f64]>;

    /// Current recursion depth.
    fn depth(&self) -> usize;

    /// Maximum allowed recursion depth.
    fn max_depth(&self) -> usize;

    /// Total sub-agent calls made.
    fn sub_call_count(&self) -> u64;
}

// ── Stub ──────────────────────────────────────────────────

pub struct StubRLMContext {
    max_depth_val: usize,
    current_depth: usize,
    context_store: Option<Vec<f64>>,
    calls: u64,
}

impl StubRLMContext {
    pub fn new(max_depth: usize) -> Self {
        Self {
            max_depth_val: max_depth,
            current_depth: 0,
            context_store: None,
            calls: 0,
        }
    }
}

impl RLMContextTrait for StubRLMContext {
    fn peek(&self, data: &[f64], chars: usize) -> Vec<f64> {
        data[..chars.min(data.len())].to_vec()
    }

    fn decompose(&self, data: &[f64]) -> Vec<Vec<f64>> {
        let n = self.max_depth_val.max(2);
        let chunk_size = (data.len() + n - 1) / n;
        data.chunks(chunk_size).map(|c| c.to_vec()).collect()
    }

    fn spawn_sub(&mut self, task: &[f64]) -> Vec<f64> {
        if self.current_depth >= self.max_depth_val {
            return task.to_vec();
        }
        self.calls += 1;
        self.current_depth += 1;
        let result = task.to_vec(); // Stub: identity
        self.current_depth -= 1;
        result
    }

    fn store_context(&mut self, data: Vec<f64>) {
        self.context_store = Some(data);
    }

    fn get_context(&self) -> Option<&[f64]> {
        self.context_store.as_deref()
    }

    fn depth(&self) -> usize { self.current_depth }
    fn max_depth(&self) -> usize { self.max_depth_val }
    fn sub_call_count(&self) -> u64 { self.calls }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_peek() {
        let ctx = StubRLMContext::new(3);
        let data: Vec<f64> = (0..100).map(|i| i as f64).collect();
        let peeked = ctx.peek(&data, 10);
        assert_eq!(peeked.len(), 10);
    }

    #[test]
    fn test_decompose() {
        let ctx = StubRLMContext::new(4);
        let data: Vec<f64> = (0..100).map(|i| i as f64).collect();
        let chunks = ctx.decompose(&data);
        assert!(chunks.len() >= 2);
        let total: usize = chunks.iter().map(|c| c.len()).sum();
        assert_eq!(total, 100);
    }

    #[test]
    fn test_spawn_at_max_depth() {
        let mut ctx = StubRLMContext::new(0);
        let task = vec![1.0, 2.0];
        let result = ctx.spawn_sub(&task);
        assert_eq!(result, task); // No recursion at depth 0
        assert_eq!(ctx.sub_call_count(), 0);
    }

    #[test]
    fn test_context_store() {
        let mut ctx = StubRLMContext::new(3);
        assert!(ctx.get_context().is_none());
        ctx.store_context(vec![1.0, 2.0, 3.0]);
        assert_eq!(ctx.get_context().unwrap(), &[1.0, 2.0, 3.0]);
    }
}
