#[derive(Debug, Clone)] // Debug lets us print structs; Clone lets us copy values cleanly
pub struct Program {
    pub capabilities: Vec<String>, // Growable list of capability names
    pub intents: Vec<IntentDecl>,    // Growable list of parsed intent blocks
    pub agents: Vec<AgentDecl>,      // Growable list of parsed agent blocks
}

#[derive(Debug, Clone)]
pub struct IntentDecl {
    pub name: String,
    pub prompt: String, // Required by parser.rs when building IntentDecl
}

#[derive(Debug, Clone)]
pub struct AgentDecl {
    pub name: String,
    pub run_target: String, // Required by parser.rs when building AgentDecl
}


