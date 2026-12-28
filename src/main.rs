mod lexer; // registers src/lexer.rs as a module
use std::fs;

fn main() {
    let source = fs::read_to_string("examples/hello.jrv")
    .expect("Could not read examples/hello.jrv"); //Result:crash with message if file missing

    let tokens = lexer::tokenize(&source); // borrow source (&) so main still owns it 
    
    for token in tokens{
        println!("{:?}" , token);

    }
}
