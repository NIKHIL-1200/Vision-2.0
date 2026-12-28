#[derive(Debug , Clone)] // Debug = print structs; Clone=copy values cleanly
pub struct program { // pub = visible outside ast.rs
    pub capabilities: Vec<String>, // Vec = growable list of Strings
    pub intents: Vec<IntentDecl>,
    pub agens: Vec<AgentDecl>,
}
#[derive(Debug,Clone)]
pub struct IntentDecl {
    pub name : String,
    pub prompt : String,

}

#[derive(Debug , Clone)]
pub struct AgentDecl {
    pub name : String,
    pub run_target: String,
}
