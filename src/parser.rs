// Import the AST structs from src/ast.rs and the Token enum from src/lexer.rs.
use crate::ast::{AgentDecl, IntentDecl, Program};
use crate::lexer::Token;

// Holds the token stream produced by lexer::tokenize() and a cursor (`pos`).
pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    // Creates a parser starting at the first token.
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    // Look at the current token without consuming it.
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    // Consume and return the current token, moving `pos` forward by 1.
    fn advance(&mut self) -> Option<Token> {
        if self.pos < self.tokens.len() {
            let tok = self.tokens[self.pos].clone();
            self.pos += 1;
            Some(tok)
        } else {
            None
        }
    }

    // Require the next token to be an identifier (like a block name).
    fn expect_ident(&mut self) -> Result<String, String> {
        match self.advance() {
            Some(Token::Identifier(name)) => Ok(name),
            other => Err(format!("Expected identifier, found {:?}", other)),
        }
    }

    // Optional string literal helper for `intent` prompts.
    fn optional_string_lit(&mut self) -> String {
        if let Some(Token::StringLit(_)) = self.peek() {
            if let Some(Token::StringLit(val)) = self.advance() {
                return val;
            }
        }
        String::new()
    }

    // Walks the token stream and builds the `Program` AST.
    pub fn parse_program(&mut self) -> Result<Program, String> {
        let mut capabilities = Vec::new();
        let mut intents = Vec::new();
        let mut agents = Vec::new();

        while let Some(tok) = self.advance() {
            match tok {
                // Stop at end-of-file.
                Token::Eof => break,

                // `capability <name>`
                Token::Capability => {
                    let name = self.expect_ident()?;
                    capabilities.push(name);
                }

                // `intent <name> [optional "prompt"]`
                Token::Intent => {
                    let name = self.expect_ident()?;
                    let prompt = self.optional_string_lit();
                    intents.push(IntentDecl { name, prompt });
                }

                // `agent <name> [optional run target identifier]`
                Token::Agent => {
                    let name = self.expect_ident()?;
                    let run_target = match self.peek() {
                        Some(Token::Identifier(_)) => self.expect_ident()?,
                        _ => String::new(),
                    };
                    agents.push(AgentDecl { name, run_target });
                }

                // Skip braces, dots, `run`, or identifiers inside blocks for v0.1.
                _ => {}
            }
        }

        Ok(Program {
            capabilities,
            intents,
            agents,
        })
    }
}