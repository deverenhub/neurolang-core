/// NeuroLang Type System
///
/// Defines the internal representation of all types in NeuroLang.
/// The type checker resolves TypeExpr (from AST) into these concrete types.
/// See specs/TYPE_SYSTEM.md for full specification.

use std::fmt;

/// Every resolved type in NeuroLang.
#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    // ── Primitives ────────────────────────────────────────
    Void,
    Bool,
    Int,
    Float,
    String,

    // ── Tensor ────────────────────────────────────────────
    /// Tensor with optional shape. `tensor` = unspecified, `tensor[64]` = 1D, `tensor[3,224,224]` = 3D
    Tensor(Option<Vec<usize>>),

    // ── Consciousness Types ───────────────────────────────
    /// The consciousness block itself — holds workspace, attention, memory, processes
    Consciousness(String), // name

    /// Global workspace: `global<tensor[N]>`
    Workspace(usize), // size

    /// Attention system: `selective<focus_points=N>`
    Attention(usize), // focus_points

    /// Phi result from integration
    PhiResult,

    /// Emergence detection result
    EmergenceResult,

    /// Consciousness state enum
    ConsciousnessState,

    // ── Memory Types ──────────────────────────────────────
    /// Working memory buffer: `buffer<N>`
    WorkingMemory(usize), // capacity

    /// Episodic memory store: `store<experiences>`
    EpisodicMemory,

    /// Semantic memory graph: `graph<concepts>`
    SemanticMemory,

    /// Procedural memory: `skills<compiled>`
    ProceduralMemory,

    /// Memory action enum (ADD, UPDATE, DELETE, NOOP, ABSTRACT, COMPILE)
    MemoryAction,

    /// Episode data structure
    Episode,

    // ── Stream Types ──────────────────────────────────────
    /// Sensory stream: `stream<data_type, rate>`
    Stream(Box<Type>, Option<StreamRate>),

    // ── RLM Types ─────────────────────────────────────────
    /// RLM context manager
    RLMContext,

    /// Sub-agent result
    SubAgentResult,

    // ── Collection Types ──────────────────────────────────
    /// List of items
    List(Box<Type>),

    /// Optional value
    Optional(Box<Type>),

    // ── Function Type ─────────────────────────────────────
    /// `fn(params) -> return_type`
    Function {
        params: Vec<Type>,
        return_type: Box<Type>,
    },

    // ── Special ───────────────────────────────────────────
    /// Type not yet resolved (during inference)
    Unresolved,

    /// Error sentinel — propagates without cascading errors
    Error,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StreamRate {
    pub value: usize,
    pub unit: String, // "fps", "hz"
}

impl Type {
    /// Check if this type is numeric (supports arithmetic).
    pub fn is_numeric(&self) -> bool {
        matches!(self, Type::Int | Type::Float | Type::Tensor(_) | Type::PhiResult)
    }

    /// Check if this type supports comparison operators.
    pub fn is_comparable(&self) -> bool {
        matches!(self, Type::Int | Type::Float | Type::String | Type::Bool | Type::PhiResult)
    }

    /// Check if this type is a consciousness-related type.
    pub fn is_consciousness_type(&self) -> bool {
        matches!(
            self,
            Type::Consciousness(_)
                | Type::Workspace(_)
                | Type::Attention(_)
                | Type::PhiResult
                | Type::EmergenceResult
                | Type::ConsciousnessState
        )
    }

    /// Check if this type is a memory type.
    pub fn is_memory_type(&self) -> bool {
        matches!(
            self,
            Type::WorkingMemory(_)
                | Type::EpisodicMemory
                | Type::SemanticMemory
                | Type::ProceduralMemory
                | Type::MemoryAction
                | Type::Episode
        )
    }

    /// Can this type be assigned to target type?
    pub fn assignable_to(&self, target: &Type) -> bool {
        if self == target {
            return true;
        }
        match (self, target) {
            // Int promotes to Float
            (Type::Int, Type::Float) => true,
            // Int/Float promote to Tensor
            (Type::Int | Type::Float, Type::Tensor(_)) => true,
            // Shaped tensor assignable to unspecified tensor
            (Type::Tensor(Some(_)), Type::Tensor(None)) => true,
            // Any type assignable to Optional of same type
            (t, Type::Optional(inner)) => t.assignable_to(inner),
            // Error propagates silently
            (Type::Error, _) | (_, Type::Error) => true,
            _ => false,
        }
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::Void => write!(f, "void"),
            Type::Bool => write!(f, "bool"),
            Type::Int => write!(f, "int"),
            Type::Float => write!(f, "float"),
            Type::String => write!(f, "string"),
            Type::Tensor(None) => write!(f, "tensor"),
            Type::Tensor(Some(dims)) => {
                let s: Vec<String> = dims.iter().map(|d| d.to_string()).collect();
                write!(f, "tensor[{}]", s.join(","))
            }
            Type::Consciousness(name) => write!(f, "consciousness<{name}>"),
            Type::Workspace(size) => write!(f, "global<tensor[{size}]>"),
            Type::Attention(fp) => write!(f, "selective<focus_points={fp}>"),
            Type::PhiResult => write!(f, "PhiResult"),
            Type::EmergenceResult => write!(f, "EmergenceResult"),
            Type::ConsciousnessState => write!(f, "ConsciousnessState"),
            Type::WorkingMemory(cap) => write!(f, "buffer<{cap}>"),
            Type::EpisodicMemory => write!(f, "store<experiences>"),
            Type::SemanticMemory => write!(f, "graph<concepts>"),
            Type::ProceduralMemory => write!(f, "skills<compiled>"),
            Type::MemoryAction => write!(f, "MemoryAction"),
            Type::Episode => write!(f, "Episode"),
            Type::Stream(inner, rate) => {
                write!(f, "stream<{inner}")?;
                if let Some(r) = rate {
                    write!(f, ", {}{}", r.value, r.unit)?;
                }
                write!(f, ">")
            }
            Type::RLMContext => write!(f, "rlm<context>"),
            Type::SubAgentResult => write!(f, "SubAgentResult"),
            Type::List(inner) => write!(f, "list<{inner}>"),
            Type::Optional(inner) => write!(f, "{inner}?"),
            Type::Function { params, return_type } => {
                let p: Vec<String> = params.iter().map(|t| t.to_string()).collect();
                write!(f, "fn({}) -> {}", p.join(", "), return_type)
            }
            Type::Unresolved => write!(f, "<unresolved>"),
            Type::Error => write!(f, "<error>"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_numeric_types() {
        assert!(Type::Int.is_numeric());
        assert!(Type::Float.is_numeric());
        assert!(Type::Tensor(None).is_numeric());
        assert!(!Type::String.is_numeric());
        assert!(!Type::Bool.is_numeric());
    }

    #[test]
    fn test_int_promotes_to_float() {
        assert!(Type::Int.assignable_to(&Type::Float));
        assert!(!Type::Float.assignable_to(&Type::Int));
    }

    #[test]
    fn test_tensor_promotion() {
        assert!(Type::Int.assignable_to(&Type::Tensor(None)));
        let shaped = Type::Tensor(Some(vec![64]));
        assert!(shaped.assignable_to(&Type::Tensor(None)));
    }

    #[test]
    fn test_optional_assignment() {
        let opt_int = Type::Optional(Box::new(Type::Int));
        assert!(Type::Int.assignable_to(&opt_int));
    }

    #[test]
    fn test_consciousness_classification() {
        assert!(Type::PhiResult.is_consciousness_type());
        assert!(Type::Workspace(256).is_consciousness_type());
        assert!(!Type::Int.is_consciousness_type());
    }

    #[test]
    fn test_memory_classification() {
        assert!(Type::EpisodicMemory.is_memory_type());
        assert!(Type::WorkingMemory(7).is_memory_type());
        assert!(!Type::Tensor(None).is_memory_type());
    }

    #[test]
    fn test_display() {
        assert_eq!(Type::Tensor(Some(vec![3, 224, 224])).to_string(), "tensor[3,224,224]");
        assert_eq!(Type::WorkingMemory(7).to_string(), "buffer<7>");
        assert_eq!(Type::Optional(Box::new(Type::Float)).to_string(), "float?");
    }
}
