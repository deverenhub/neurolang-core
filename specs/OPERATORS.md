# NeuroLang Operator Precedence & Associativity
## TASK-005 | Specification Document | LOCKED

**Version:** 1.0  
**Status:** LOCKED — Changes require version bump + human approval  
**Depends On:** TASK-003 (Keywords), TASK-004 (Type System)  
**Downstream Dependents:** TASK-002 (Grammar), TASK-020 (Parser Implementation)

---

## Design Principles

1. **Familiar.** Follow Rust/Python precedence for standard operators. Developers shouldn't have to relearn math.
2. **Consciousness operators are explicit.** No implicit consciousness operations — always use method syntax.
3. **No surprises.** When in doubt, require parentheses rather than inventing new precedence levels.

---

## Operator Precedence Table

Highest precedence (tightest binding) at top. Lowest at bottom.

| Level | Category | Operators | Associativity | Example |
|-------|----------|-----------|--------------|---------|
| 14 | Grouping | `( )` | N/A | `(a + b) * c` |
| 13 | Member access | `.` | Left | `self.memory.episodic.store(x)` |
| 12 | Index / Call | `[ ]`, `( )` | Left | `t[0]`, `f(x)` |
| 11 | Unary | `-`, `!` | Right (prefix) | `-x`, `!flag` |
| 10 | Cast | `as` | Left | `x as float` |
| 9 | Multiplicative | `*`, `/`, `%` | Left | `a * b / c` |
| 8 | Additive | `+`, `-` | Left | `a + b - c` |
| 7 | Range | `..` | None | `0..10`, `t[0..5]` |
| 6 | Matrix multiply | `@` | Left | `a @ b` |
| 5 | Comparison | `==`, `!=`, `<`, `>`, `<=`, `>=` | None (no chaining) | `phi > 0.3` |
| 4 | Logical AND | `&&` | Left | `a && b` |
| 3 | Logical OR | `\|\|` | Left | `a \|\| b` |
| 2 | Null coalesce | `??` | Right | `optional_val ?? default` |
| 1 | Assignment | `=` | Right | `let x = 42` |

---

## Operator Details

### Arithmetic Operators

| Operator | Name | Operand Types | Result Type | Notes |
|----------|------|--------------|-------------|-------|
| `+` | Add | `int+int`, `float+float`, `tensor+tensor`, `string+string` | Same as operands | Tensor: element-wise with broadcasting |
| `-` | Subtract | `int`, `float`, `tensor` | Same as operands | Tensor: element-wise |
| `*` | Multiply | `int`, `float`, `tensor`, `int*tensor` (scalar) | Same or tensor | Scalar * tensor = scaled tensor |
| `/` | Divide | `int`, `float`, `tensor` | `float` (int/int → float) | Division by zero = runtime error |
| `%` | Modulo | `int`, `float` | Same as operands | Not defined for tensors |
| `-` (unary) | Negate | `int`, `float`, `tensor` | Same | Element-wise for tensors |
| `@` | MatMul | `tensor @ tensor` | `tensor` | Matrix multiplication (requires compatible shapes) |

### Comparison Operators

| Operator | Name | Returns | Notes |
|----------|------|---------|-------|
| `==` | Equal | `bool` | Tensor: element-wise → `tensor<bool>` |
| `!=` | Not equal | `bool` | Tensor: element-wise |
| `<` | Less than | `bool` | Works with `phi` types (compares `.value`) |
| `>` | Greater than | `bool` | Works with `phi` types |
| `<=` | Less or equal | `bool` | |
| `>=` | Greater or equal | `bool` | |

**No chaining:** `a < b < c` is a syntax error. Use `a < b && b < c`.

### Logical Operators

| Operator | Name | Operand Types | Notes |
|----------|------|--------------|-------|
| `&&` | Logical AND | `bool`, `emergence` | Short-circuit: right side not evaluated if left is false |
| `\|\|` | Logical OR | `bool`, `emergence` | Short-circuit: right side not evaluated if left is true |
| `!` | Logical NOT | `bool`, `emergence` | Prefix unary |

`emergence` values use implicit bool coercion (`.is_emergent`) in logical contexts.

### Special Operators

| Operator | Name | Example | Description |
|----------|------|---------|-------------|
| `..` | Range | `0..10` | Exclusive range for loops and slicing |
| `..=` | Inclusive range | `0..=10` | Inclusive of both endpoints |
| `as` | Type cast | `x as float` | Explicit type coercion |
| `??` | Null coalesce | `data ?? zeros(10)` | Return left if non-null, else right |
| `?.` | Optional chain | `self.sensors.vision?.read()` | Return null if left is null |

### Assignment

| Operator | Name | Example | Notes |
|----------|------|---------|-------|
| `=` | Assign | `let x = 42` | Only valid in `let` bindings. Variables immutable by default. |

**No compound assignment in Phase A.** No `+=`, `-=`, `*=`. This keeps the grammar simpler. Phase B may add these.

**Mutation:** Variables are immutable by default. Mutable bindings are not part of Phase A. State changes happen through consciousness methods (`self.memory.store(...)`) not through variable mutation. This is a deliberate design choice — consciousness state should change through defined interfaces, not arbitrary variable reassignment.

---

## Punctuation & Delimiters

| Symbol | Name | Usage |
|--------|------|-------|
| `{` `}` | Braces | Block delimiters, consciousness body, match arms |
| `(` `)` | Parentheses | Grouping, function calls, tuple literals |
| `[` `]` | Brackets | Array literals, tensor indexing, type parameters |
| `<` `>` | Angle brackets | Generic type parameters: `tensor<f32>`, `buffer<7>` |
| `:` | Colon | Type annotations, field definitions |
| `::` | Path separator | Reserved for future module paths (Phase B) |
| `,` | Comma | Separator in lists, function args, type params |
| `;` | Semicolon | **NOT USED.** Statements end at newline or `}` |
| `->` | Arrow | Return type annotation: `process f() -> int` |
| `=>` | Fat arrow | Match arm: `ADD => self.store(x)` |
| `?` | Optional | Optional type: `tensor?`, optional field: `vision?:` |

**No semicolons.** NeuroLang uses newlines as statement terminators (like Python/Go), with `{}` for blocks. Expressions can continue on the next line after an operator:

```neurolang
let result = long_expression +
    another_part +            // continues because line ends with operator
    final_part
```

---

## Operator Overloading

**Phase A: No custom operator overloading.** Operators have fixed behavior per type.

**Phase B (potential):** Consciousness types may define custom `integrate` behavior via trait implementation, but this would not use operator syntax — it would remain method-based.

---

## Parsing Notes for TASK-020 (Parser)

### Pratt Parsing Recommended

The precedence table maps directly to a Pratt parser (top-down operator precedence). Each level becomes a binding power:

```rust
fn prefix_binding_power(op: &Token) -> Option<((), u8)> {
    match op {
        Token::Minus => Some(((), 23)),  // Unary -  (level 11 * 2 + 1)
        Token::Not   => Some(((), 23)),  // Unary !
        _ => None,
    }
}

fn infix_binding_power(op: &Token) -> Option<(u8, u8)> {
    match op {
        // Left-associative: (left_bp, right_bp) where right > left
        Token::Or      => Some((5, 6)),    // Level 3
        Token::And     => Some((7, 8)),    // Level 4
        Token::Eq | Token::NotEq | Token::Lt | Token::Gt 
            | Token::LtEq | Token::GtEq 
                       => Some((9, 10)),   // Level 5
        Token::At      => Some((11, 12)),  // Level 6 (@)
        Token::Plus | Token::Minus 
                       => Some((15, 16)),  // Level 8
        Token::Star | Token::Slash | Token::Percent 
                       => Some((17, 18)),  // Level 9
        Token::As      => Some((19, 20)),  // Level 10
        Token::Dot     => Some((27, 28)),  // Level 13
        
        // Right-associative: (left_bp, right_bp) where left > right
        Token::NullCoalesce => Some((4, 3)),  // Level 2 (??)
        Token::Assign       => Some((2, 1)),  // Level 1
        
        // Non-associative
        Token::Range   => Some((13, 14)),  // Level 7 (..)
        _ => None,
    }
}
```

### Ambiguity Resolutions

| Ambiguity | Resolution |
|-----------|-----------|
| `<` as comparison vs generic type param | Context-sensitive: after `tensor` it's a type param, after expression it's comparison |
| `-` as unary vs binary | Standard prefix/infix distinction via preceding token |
| `?` as optional type vs null coalesce part | `?` after type = optional, `??` between expressions = coalesce |
| `(` as grouping vs function call | After identifier/`.` = call, otherwise = grouping |

---

## Summary

| Category | Count |
|----------|-------|
| Arithmetic operators | 7 (including unary `-` and `@`) |
| Comparison operators | 6 |
| Logical operators | 3 |
| Special operators | 5 (`..`, `..=`, `as`, `??`, `?.`) |
| Assignment | 1 |
| Punctuation/delimiters | 12 |
| Precedence levels | 14 |
| **Total operators** | **22** |

---

## Approval

- [ ] Human review complete
- [ ] Consistent with TASK-003 Keywords (no keyword-operator conflicts)
- [ ] Consistent with TASK-004 Type System (coercion rules match)
- [ ] No semicolons (newline-terminated design confirmed)
- [ ] Pratt parser binding powers verified
- [ ] All ambiguities have documented resolutions

**SHA-256 of this document:** _(to be computed after final approval)_

---

*TASK-005 Complete | Agent: Orchestrator | Confidence: 95%*
