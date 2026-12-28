#[derive(Debug, Clone, PartialEq)] // lets us print tokens ({:?}) and compare them in tests
pub enum Token {
    Capability, Intent, Agent, Run, // language keywords
    Identifier(String),               // names like fs, read, greet, starter
    StringLit(String),                // text inside "..."
    LBrace, RBrace, Dot,              // { } .
    Eof,                              // end-of-file marker
}

pub fn tokenize(input: &str) -> Vec<Token> { // &str = borrowed text slice; Vec = growable list
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable(); // peekable lets us inspect next char without eating it

    while let Some(&ch) = chars.peek() {
        match ch {
            c if c.is_whitespace() => { chars.next(); } // ignore spaces/newlines
            '{' => { tokens.push(Token::LBrace); chars.next(); }
            '}' => { tokens.push(Token::RBrace); chars.next(); }
            '.' => { tokens.push(Token::Dot);    chars.next(); }
            '"' => {
                chars.next(); // skip opening quote
                let mut value = String::new();
                while let Some(c) = chars.next() {
                    if c == '"' { break; }
                    value.push(c);
                }
                tokens.push(Token::StringLit(value));
            }
            c if c.is_alphabetic() || c == '_' => {
                let mut word = String::new();
                while let Some(&c) = chars.peek() {
                    if c.is_alphanumeric() || c == '_' {
                        word.push(c);
                        chars.next();
                    } else { break; }
                }
                let token = match word.as_str() { // match = switch statement (must cover all cases)
                    "capability" => Token::Capability,
                    "intent"     => Token::Intent,
                    "agent"      => Token::Agent,
                    "run"        => Token::Run,
                    _            => Token::Identifier(word), // _ = fallback/default
                };
                tokens.push(token);
            }
            _ => { chars.next(); } // skip unrecognized chars for v0.1
        }
    }

    tokens.push(Token::Eof);
    tokens // no semicolon = implicit return value
}