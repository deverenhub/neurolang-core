/// NeuroLang Abstract Syntax Tree
///
/// Every production rule in specs/NEUROLANG_GRAMMAR.md maps to an AST node.
/// The parser builds this tree; the type checker validates it; codegen emits Python from it.

use std::fmt;

/// Source location for error reporting.
#[derive(Debug, Clone, PartialEq)]
pub struct Span {
    pub line: usize,
    pub column: usize,
    pub length: usize,
}

/// Top-level program: one or more consciousness declarations.
#[derive(Debug, Clone)]
pub struct Program {
    pub consciousnesses: Vec<ConsciousnessDecl>,
}

/// `consciousness Name { ... }`
#[derive(Debug, Clone)]
pub struct ConsciousnessDecl {
    pub name: String,
    pub workspace: Option<WorkspaceDecl>,
    pub attention: Option<AttentionDecl>,
    pub memory: Option<MemoryDecl>,
    pub sensors: Option<SensorsDecl>,
    pub context: Option<ContextDecl>,
    pub processes: Vec<ProcessDecl>,
    pub span: Span,
}

/// `workspace: global<tensor[N]>`
#[derive(Debug, Clone)]
pub struct WorkspaceDecl {
    pub kind: String, // "global"
    pub size: usize,
    pub span: Span,
}

/// `attention: selective<focus_points=N>`
#[derive(Debug, Clone)]
pub struct AttentionDecl {
    pub kind: String, // "selective"
    pub focus_points: usize,
    pub span: Span,
}

/// `memory: { working: buffer<N>, episodic: store<experiences>, ... }`
#[derive(Debug, Clone)]
pub struct MemoryDecl {
    pub components: Vec<MemoryComponent>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct MemoryComponent {
    pub name: String,        // "working", "episodic", "semantic", "procedural"
    pub kind: String,        // "buffer", "store", "graph", "skills"
    pub type_param: String,  // "7", "experiences", "concepts", "compiled"
    pub span: Span,
}

/// `sensors: { vision?: stream<...>, audio?: stream<...> }`
#[derive(Debug, Clone)]
pub struct SensorsDecl {
    pub streams: Vec<SensorStream>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct SensorStream {
    pub name: String,
    pub optional: bool,
    pub data_type: TypeExpr,
    pub span: Span,
}

/// `context: rlm<python_repl> { ... }`
#[derive(Debug, Clone)]
pub struct ContextDecl {
    pub backend: String,
    pub config: Vec<(String, Expr)>,
    pub span: Span,
}

/// `process name(params) -> ReturnType { body }`
/// `recursive process name(...) -> ReturnType { body }`
#[derive(Debug, Clone)]
pub struct ProcessDecl {
    pub name: String,
    pub is_recursive: bool,
    pub params: Vec<Param>,
    pub return_type: Option<TypeExpr>,
    pub body: Block,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: String,
    pub type_expr: TypeExpr,
    pub default: Option<Expr>,
    pub span: Span,
}

/// Block of statements: `{ stmt; stmt; ... }`
#[derive(Debug, Clone)]
pub struct Block {
    pub statements: Vec<Stmt>,
    pub span: Span,
}

// ── Type Expressions ──────────────────────────────────────

#[derive(Debug, Clone)]
pub enum TypeExpr {
    /// Simple named type: `void`, `bool`, `int`, `float`, `string`
    Simple(String, Span),

    /// Tensor type: `tensor`, `tensor[N]`, `tensor[H,W,C]`
    Tensor(Vec<usize>, Span),

    /// Stream type: `stream<data_type, rate>`
    Stream(Box<TypeExpr>, Option<String>, Span),

    /// Memory types: `buffer<N>`, `store<T>`, `graph<T>`, `skills<T>`
    Memory(String, String, Span),

    /// Generic with params: `global<tensor[N]>`, `selective<focus_points=3>`
    Generic(String, Vec<TypeParam>, Span),

    /// Optional: `type?`
    Optional(Box<TypeExpr>, Span),

    /// Function type: `fn(A, B) -> C`
    Function(Vec<TypeExpr>, Box<TypeExpr>, Span),
}

#[derive(Debug, Clone)]
pub enum TypeParam {
    Positional(TypeExpr),
    Named(String, Expr),
}

// ── Statements ────────────────────────────────────────────

#[derive(Debug, Clone)]
pub enum Stmt {
    /// `let name = expr` or `let name: Type = expr`
    Let {
        name: String,
        type_annotation: Option<TypeExpr>,
        value: Expr,
        span: Span,
    },

    /// `name = expr`, `name += expr`, etc.
    Assignment {
        target: Expr,
        op: AssignOp,
        value: Expr,
        span: Span,
    },

    /// `return expr`
    Return {
        value: Option<Expr>,
        span: Span,
    },

    /// `if cond { ... } else { ... }`
    If {
        condition: Expr,
        then_block: Block,
        else_block: Option<Block>,
        span: Span,
    },

    /// `for name in iterable { ... }`
    For {
        variable: String,
        iterable: Expr,
        body: Block,
        span: Span,
    },

    /// `parallel for name in iterable { ... }`
    ParallelFor {
        variable: String,
        iterable: Expr,
        body: Block,
        span: Span,
    },

    /// `match expr { pattern => body, ... }`
    Match {
        subject: Expr,
        arms: Vec<MatchArm>,
        span: Span,
    },

    /// `dream { ... }`
    Dream {
        body: Block,
        span: Span,
    },

    /// Bare expression as statement: `self.workspace.broadcast(data)`
    Expression {
        expr: Expr,
        span: Span,
    },
}

#[derive(Debug, Clone)]
pub enum AssignOp {
    Assign,   // =
    AddAssign, // +=
    SubAssign, // -=
}

#[derive(Debug, Clone)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub body: MatchBody,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum Pattern {
    Identifier(String),
    Wildcard, // _
}

#[derive(Debug, Clone)]
pub enum MatchBody {
    Expr(Expr),
    Block(Block),
}

// ── Expressions ───────────────────────────────────────────

#[derive(Debug, Clone)]
pub enum Expr {
    // Literals
    IntLiteral(i64, Span),
    FloatLiteral(f64, Span),
    StringLiteral(String, Span),
    BoolLiteral(bool, Span),

    // Identifier
    Identifier(String, Span),

    // Self access: `self.workspace.contents`
    SelfAccess(Vec<String>, Span),

    // Tensor literal: `tensor([1.0, 2.0, 3.0])`
    TensorLiteral(Vec<Expr>, Span),

    // Binary operations: `a + b`, `a && b`, etc.
    Binary {
        left: Box<Expr>,
        op: BinaryOp,
        right: Box<Expr>,
        span: Span,
    },

    // Unary operations: `!a`, `-a`
    Unary {
        op: UnaryOp,
        operand: Box<Expr>,
        span: Span,
    },

    // Function/method call: `foo(a, b)`, `self.integrate(x, y)`
    Call {
        callee: Box<Expr>,
        args: Vec<CallArg>,
        span: Span,
    },

    // Field access: `obj.field`
    FieldAccess {
        object: Box<Expr>,
        field: String,
        span: Span,
    },

    // Index access: `arr[i]`
    Index {
        object: Box<Expr>,
        index: Box<Expr>,
        span: Span,
    },

    // Optional chaining: `obj?.field`
    OptionalChain {
        object: Box<Expr>,
        field: String,
        span: Span,
    },

    // Null coalescing: `a ?? b`
    NullCoalesce {
        left: Box<Expr>,
        right: Box<Expr>,
        span: Span,
    },

    // Range: `start..end`
    Range {
        start: Box<Expr>,
        end: Box<Expr>,
        span: Span,
    },

    // Parallel for expression: `parallel for x in items { expr }`
    ParallelForExpr {
        variable: String,
        iterable: Box<Expr>,
        body: Box<Expr>,
        span: Span,
    },

    // Emerge shorthand: `emerge(data)`
    Emerge {
        data: Box<Expr>,
        span: Span,
    },
}

#[derive(Debug, Clone)]
pub struct CallArg {
    pub name: Option<String>, // Named arg: `weight=0.7`
    pub value: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOp {
    Add,        // +
    Sub,        // -
    Mul,        // *
    Div,        // /
    Mod,        // %
    MatMul,     // @
    Pow,        // **
    Eq,         // ==
    NotEq,      // !=
    Less,       // <
    Greater,    // >
    LessEq,     // <=
    GreaterEq,  // >=
    And,        // &&
    Or,         // ||
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOp {
    Neg, // -
    Not, // !
}

impl fmt::Display for BinaryOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BinaryOp::Add => write!(f, "+"),
            BinaryOp::Sub => write!(f, "-"),
            BinaryOp::Mul => write!(f, "*"),
            BinaryOp::Div => write!(f, "/"),
            BinaryOp::Mod => write!(f, "%"),
            BinaryOp::MatMul => write!(f, "@"),
            BinaryOp::Pow => write!(f, "**"),
            BinaryOp::Eq => write!(f, "=="),
            BinaryOp::NotEq => write!(f, "!="),
            BinaryOp::Less => write!(f, "<"),
            BinaryOp::Greater => write!(f, ">"),
            BinaryOp::LessEq => write!(f, "<="),
            BinaryOp::GreaterEq => write!(f, ">="),
            BinaryOp::And => write!(f, "&&"),
            BinaryOp::Or => write!(f, "||"),
        }
    }
}
