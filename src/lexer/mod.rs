/// NeuroLang Lexer — Tokenizes .nl source files
///
/// Recognizes all 18 locked keywords, 22 operators, and standard literals.
/// See specs/KEYWORDS.md and specs/OPERATORS.md for full definitions.

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // ── Keywords (18 locked) ──────────────────────────────
    Consciousness,
    Process,
    Memory,
    Stream,
    Tensor,
    Parallel,
    Dream,
    Emerge,
    Recursive,
    Context,
    Match,
    If,
    Else,
    For,
    In,
    Let,
    Return,
    Void,

    // ── Literals ──────────────────────────────────────────
    IntLiteral(i64),
    FloatLiteral(f64),
    StringLiteral(String),
    BoolLiteral(bool),

    // ── Identifiers ───────────────────────────────────────
    Identifier(String),

    // ── Operators ─────────────────────────────────────────
    Plus,           // +
    Minus,          // -
    Star,           // *
    Slash,          // /
    Percent,        // %
    At,             // @ (matmul)
    StarStar,       // ** (power)
    EqEq,           // ==
    BangEq,         // !=
    Less,           // <
    Greater,        // >
    LessEq,         // <=
    GreaterEq,      // >=
    And,            // &&
    Or,             // ||
    Bang,           // !
    Eq,             // =
    PlusEq,         // +=
    MinusEq,        // -=
    Dot,            // .
    QuestionDot,    // ?.
    DoubleQuestion, // ??
    Arrow,          // ->
    FatArrow,       // =>
    DotDot,         // ..

    // ── Delimiters ────────────────────────────────────────
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Comma,
    Colon,
    Semicolon,
    Question,

    // ── Special ───────────────────────────────────────────
    Newline,
    Eof,
    Error(String),
}

#[derive(Debug, Clone)]
pub struct SpannedToken {
    pub token: Token,
    pub line: usize,
    pub column: usize,
    pub length: usize,
}

/// Tokenize a NeuroLang source string into a list of tokens.
pub fn tokenize(source: &str) -> Vec<SpannedToken> {
    let mut tokens = Vec::new();
    let mut chars = source.char_indices().peekable();
    let mut line = 1;
    let mut col = 1;

    while let Some(&(pos, ch)) = chars.peek() {
        match ch {
            // Whitespace (not newline)
            ' ' | '\t' | '\r' => {
                chars.next();
                col += 1;
            }

            // Newline
            '\n' => {
                chars.next();
                line += 1;
                col = 1;
            }

            // Comments
            '/' if matches!(source.as_bytes().get(pos + 1), Some(b'/')) => {
                // Line comment — skip to end of line
                while let Some(&(_, c)) = chars.peek() {
                    chars.next();
                    if c == '\n' {
                        line += 1;
                        col = 1;
                        break;
                    }
                }
            }

            // String literals
            '"' => {
                chars.next();
                let start_col = col;
                col += 1;
                let mut s = String::new();
                loop {
                    match chars.next() {
                        Some((_, '"')) => {
                            col += 1;
                            break;
                        }
                        Some((_, '\\')) => {
                            col += 1;
                            if let Some((_, escaped)) = chars.next() {
                                col += 1;
                                match escaped {
                                    'n' => s.push('\n'),
                                    't' => s.push('\t'),
                                    '"' => s.push('"'),
                                    '\\' => s.push('\\'),
                                    _ => {
                                        s.push('\\');
                                        s.push(escaped);
                                    }
                                }
                            }
                        }
                        Some((_, c)) => {
                            col += 1;
                            s.push(c);
                        }
                        None => {
                            tokens.push(SpannedToken {
                                token: Token::Error("Unterminated string".into()),
                                line,
                                column: start_col,
                                length: s.len() + 1,
                            });
                            break;
                        }
                    }
                }
                tokens.push(SpannedToken {
                    token: Token::StringLiteral(s.clone()),
                    line,
                    column: start_col,
                    length: s.len() + 2,
                });
            }

            // Numbers
            '0'..='9' => {
                let start_col = col;
                let mut num_str = String::new();
                let mut is_float = false;

                while let Some(&(_, c)) = chars.peek() {
                    if c.is_ascii_digit() {
                        num_str.push(c);
                        chars.next();
                        col += 1;
                    } else if c == '.' && !is_float {
                        is_float = true;
                        num_str.push(c);
                        chars.next();
                        col += 1;
                    } else {
                        break;
                    }
                }

                let token = if is_float {
                    match num_str.parse::<f64>() {
                        Ok(f) => Token::FloatLiteral(f),
                        Err(_) => Token::Error(format!("Invalid float: {num_str}")),
                    }
                } else {
                    match num_str.parse::<i64>() {
                        Ok(i) => Token::IntLiteral(i),
                        Err(_) => Token::Error(format!("Invalid integer: {num_str}")),
                    }
                };

                tokens.push(SpannedToken {
                    token,
                    line,
                    column: start_col,
                    length: num_str.len(),
                });
            }

            // Identifiers & Keywords
            'a'..='z' | 'A'..='Z' | '_' => {
                let start_col = col;
                let mut ident = String::new();

                while let Some(&(_, c)) = chars.peek() {
                    if c.is_alphanumeric() || c == '_' {
                        ident.push(c);
                        chars.next();
                        col += 1;
                    } else {
                        break;
                    }
                }

                let token = match ident.as_str() {
                    "consciousness" => Token::Consciousness,
                    "process" => Token::Process,
                    "memory" => Token::Memory,
                    "stream" => Token::Stream,
                    "tensor" => Token::Tensor,
                    "parallel" => Token::Parallel,
                    "dream" => Token::Dream,
                    "emerge" => Token::Emerge,
                    "recursive" => Token::Recursive,
                    "context" => Token::Context,
                    "match" => Token::Match,
                    "if" => Token::If,
                    "else" => Token::Else,
                    "for" => Token::For,
                    "in" => Token::In,
                    "let" => Token::Let,
                    "return" => Token::Return,
                    "void" => Token::Void,
                    "true" => Token::BoolLiteral(true),
                    "false" => Token::BoolLiteral(false),
                    _ => Token::Identifier(ident.clone()),
                };

                tokens.push(SpannedToken {
                    token,
                    line,
                    column: start_col,
                    length: ident.len(),
                });
            }

            // Multi-char operators
            '=' => {
                chars.next();
                let start_col = col;
                col += 1;
                if matches!(chars.peek(), Some(&(_, '='))) {
                    chars.next();
                    col += 1;
                    tokens.push(SpannedToken { token: Token::EqEq, line, column: start_col, length: 2 });
                } else if matches!(chars.peek(), Some(&(_, '>'))) {
                    chars.next();
                    col += 1;
                    tokens.push(SpannedToken { token: Token::FatArrow, line, column: start_col, length: 2 });
                } else {
                    tokens.push(SpannedToken { token: Token::Eq, line, column: start_col, length: 1 });
                }
            }

            '!' => {
                chars.next();
                let start_col = col;
                col += 1;
                if matches!(chars.peek(), Some(&(_, '='))) {
                    chars.next();
                    col += 1;
                    tokens.push(SpannedToken { token: Token::BangEq, line, column: start_col, length: 2 });
                } else {
                    tokens.push(SpannedToken { token: Token::Bang, line, column: start_col, length: 1 });
                }
            }

            '<' => {
                chars.next();
                let start_col = col;
                col += 1;
                if matches!(chars.peek(), Some(&(_, '='))) {
                    chars.next();
                    col += 1;
                    tokens.push(SpannedToken { token: Token::LessEq, line, column: start_col, length: 2 });
                } else {
                    tokens.push(SpannedToken { token: Token::Less, line, column: start_col, length: 1 });
                }
            }

            '>' => {
                chars.next();
                let start_col = col;
                col += 1;
                if matches!(chars.peek(), Some(&(_, '='))) {
                    chars.next();
                    col += 1;
                    tokens.push(SpannedToken { token: Token::GreaterEq, line, column: start_col, length: 2 });
                } else {
                    tokens.push(SpannedToken { token: Token::Greater, line, column: start_col, length: 1 });
                }
            }

            '&' => {
                chars.next();
                let start_col = col;
                col += 1;
                if matches!(chars.peek(), Some(&(_, '&'))) {
                    chars.next();
                    col += 1;
                    tokens.push(SpannedToken { token: Token::And, line, column: start_col, length: 2 });
                } else {
                    tokens.push(SpannedToken { token: Token::Error("Expected '&&'".into()), line, column: start_col, length: 1 });
                }
            }

            '|' => {
                chars.next();
                let start_col = col;
                col += 1;
                if matches!(chars.peek(), Some(&(_, '|'))) {
                    chars.next();
                    col += 1;
                    tokens.push(SpannedToken { token: Token::Or, line, column: start_col, length: 2 });
                } else {
                    tokens.push(SpannedToken { token: Token::Error("Expected '||'".into()), line, column: start_col, length: 1 });
                }
            }

            '+' => {
                chars.next();
                let start_col = col;
                col += 1;
                if matches!(chars.peek(), Some(&(_, '='))) {
                    chars.next();
                    col += 1;
                    tokens.push(SpannedToken { token: Token::PlusEq, line, column: start_col, length: 2 });
                } else {
                    tokens.push(SpannedToken { token: Token::Plus, line, column: start_col, length: 1 });
                }
            }

            '-' => {
                chars.next();
                let start_col = col;
                col += 1;
                if matches!(chars.peek(), Some(&(_, '='))) {
                    chars.next();
                    col += 1;
                    tokens.push(SpannedToken { token: Token::MinusEq, line, column: start_col, length: 2 });
                } else if matches!(chars.peek(), Some(&(_, '>'))) {
                    chars.next();
                    col += 1;
                    tokens.push(SpannedToken { token: Token::Arrow, line, column: start_col, length: 2 });
                } else {
                    tokens.push(SpannedToken { token: Token::Minus, line, column: start_col, length: 1 });
                }
            }

            '*' => {
                chars.next();
                let start_col = col;
                col += 1;
                if matches!(chars.peek(), Some(&(_, '*'))) {
                    chars.next();
                    col += 1;
                    tokens.push(SpannedToken { token: Token::StarStar, line, column: start_col, length: 2 });
                } else {
                    tokens.push(SpannedToken { token: Token::Star, line, column: start_col, length: 1 });
                }
            }

            '.' => {
                chars.next();
                let start_col = col;
                col += 1;
                if matches!(chars.peek(), Some(&(_, '.'))) {
                    chars.next();
                    col += 1;
                    tokens.push(SpannedToken { token: Token::DotDot, line, column: start_col, length: 2 });
                } else {
                    tokens.push(SpannedToken { token: Token::Dot, line, column: start_col, length: 1 });
                }
            }

            '?' => {
                chars.next();
                let start_col = col;
                col += 1;
                if matches!(chars.peek(), Some(&(_, '.'))) {
                    chars.next();
                    col += 1;
                    tokens.push(SpannedToken { token: Token::QuestionDot, line, column: start_col, length: 2 });
                } else if matches!(chars.peek(), Some(&(_, '?'))) {
                    chars.next();
                    col += 1;
                    tokens.push(SpannedToken { token: Token::DoubleQuestion, line, column: start_col, length: 2 });
                } else {
                    tokens.push(SpannedToken { token: Token::Question, line, column: start_col, length: 1 });
                }
            }

            // Single-char operators & delimiters
            '/' => { chars.next(); tokens.push(SpannedToken { token: Token::Slash, line, column: col, length: 1 }); col += 1; }
            '%' => { chars.next(); tokens.push(SpannedToken { token: Token::Percent, line, column: col, length: 1 }); col += 1; }
            '@' => { chars.next(); tokens.push(SpannedToken { token: Token::At, line, column: col, length: 1 }); col += 1; }
            '(' => { chars.next(); tokens.push(SpannedToken { token: Token::LParen, line, column: col, length: 1 }); col += 1; }
            ')' => { chars.next(); tokens.push(SpannedToken { token: Token::RParen, line, column: col, length: 1 }); col += 1; }
            '{' => { chars.next(); tokens.push(SpannedToken { token: Token::LBrace, line, column: col, length: 1 }); col += 1; }
            '}' => { chars.next(); tokens.push(SpannedToken { token: Token::RBrace, line, column: col, length: 1 }); col += 1; }
            '[' => { chars.next(); tokens.push(SpannedToken { token: Token::LBracket, line, column: col, length: 1 }); col += 1; }
            ']' => { chars.next(); tokens.push(SpannedToken { token: Token::RBracket, line, column: col, length: 1 }); col += 1; }
            ',' => { chars.next(); tokens.push(SpannedToken { token: Token::Comma, line, column: col, length: 1 }); col += 1; }
            ':' => { chars.next(); tokens.push(SpannedToken { token: Token::Colon, line, column: col, length: 1 }); col += 1; }
            ';' => { chars.next(); tokens.push(SpannedToken { token: Token::Semicolon, line, column: col, length: 1 }); col += 1; }

            // Unknown character
            _ => {
                chars.next();
                tokens.push(SpannedToken {
                    token: Token::Error(format!("Unexpected character: '{ch}'")),
                    line,
                    column: col,
                    length: 1,
                });
                col += 1;
            }
        }
    }

    tokens.push(SpannedToken { token: Token::Eof, line, column: col, length: 0 });
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keywords() {
        let source = "consciousness process memory stream tensor parallel dream emerge recursive context match if else for in let return void";
        let tokens = tokenize(source);
        assert!(matches!(tokens[0].token, Token::Consciousness));
        assert!(matches!(tokens[1].token, Token::Process));
        assert!(matches!(tokens[2].token, Token::Memory));
        assert!(matches!(tokens[17].token, Token::Void));
    }

    #[test]
    fn test_hello_consciousness() {
        let source = r#"consciousness HelloWorld {
    workspace: global<tensor[64]>
    process greet() -> void {
        let message = tensor([1.0, 0.0])
        self.workspace.broadcast(message)
    }
}"#;
        let tokens = tokenize(source);
        assert!(matches!(tokens[0].token, Token::Consciousness));
        assert!(matches!(tokens[1].token, Token::Identifier(_)));
        let errors: Vec<_> = tokens.iter().filter(|t| matches!(t.token, Token::Error(_))).collect();
        assert!(errors.is_empty(), "Unexpected errors: {:?}", errors);
    }

    #[test]
    fn test_operators() {
        let source = "+ - * / % @ ** == != < > <= >= && || ! = += -= . ?. ?? -> => ..";
        let tokens = tokenize(source);
        assert!(matches!(tokens[0].token, Token::Plus));
        assert!(matches!(tokens[6].token, Token::StarStar));
        assert!(matches!(tokens[19].token, Token::Dot));
        assert!(matches!(tokens[20].token, Token::QuestionDot));
        assert!(matches!(tokens[21].token, Token::DoubleQuestion));
    }

    #[test]
    fn test_numbers() {
        let tokens = tokenize("42 3.14 0 100");
        assert!(matches!(tokens[0].token, Token::IntLiteral(42)));
        assert!(matches!(tokens[1].token, Token::FloatLiteral(f) if (f - 3.14).abs() < 0.001));
    }

    #[test]
    fn test_string_literal() {
        let tokens = tokenize(r#""hello world""#);
        assert!(matches!(&tokens[0].token, Token::StringLiteral(s) if s == "hello world"));
    }

    #[test]
    fn test_booleans() {
        let tokens = tokenize("true false");
        assert!(matches!(tokens[0].token, Token::BoolLiteral(true)));
        assert!(matches!(tokens[1].token, Token::BoolLiteral(false)));
    }

    #[test]
    fn test_line_comment() {
        let tokens = tokenize("let x = 5 // this is a comment\nlet y = 10");
        // Should have: let, x, =, 5, let, y, =, 10, EOF
        let non_trivial: Vec<_> = tokens.iter()
            .filter(|t| !matches!(t.token, Token::Eof))
            .collect();
        assert_eq!(non_trivial.len(), 8);
    }
}
