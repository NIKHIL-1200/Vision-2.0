// Register the modules that live inside src/
mod ast;
mod lexer;
mod parser;

use parser::Parser;
use std::fs;

fn main() {
    // Read the .jrv source file into a String (panics with message if missing).
    let source = fs::read_to_string("examples/hello.jrv")
        .expect("Could not read examples/hello.jrv");

    // Step 1 (Day 1): Borrow `source` (&source) to produce flat tokens.
    let tokens = lexer::tokenize(&source);

    // Clone the tokens so we can print them AND pass ownership to the parser.
    for token in &tokens {
        println!("{:?}", token);
    }

    // Step 2 (Day 2): Turn the token stream into the `Program` AST.
    let mut parser = Parser::new(tokens);
    match parser.parse_program() {
        Ok(program) => println!("{:#?}", program),
        Err(err) => eprintln!("Parse error: {}", err),
    }
}