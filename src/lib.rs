// lib.rs — LLML library entry points
pub mod ast;
pub mod builtins;
pub mod interp;
pub mod json;
pub mod lexer;
pub mod modules;
pub mod parser;
pub mod repl;
pub mod rng;
pub mod value;

use interp::Interp;

/// Compile LLML source into an AST. Err is a formatted, line-numbered message.
pub fn compile(src: &str) -> Result<Vec<ast::Stmt>, String> {
    let toks = lexer::lex(src).map_err(|e| format!("line {}: {}", e.line, e.msg))?;
    parser::parse(toks)
}

/// A ready-to-run interpreter preloaded with every builtin and module.
pub fn new_interp() -> Interp {
    Interp::new(builtins::make_globals())
}

/// Run LLML source end-to-end. Ok holds everything printed by the program.
pub fn run_source(src: &str) -> Result<String, String> {
    let program = compile(src)?;
    let mut it = new_interp();
    it.run(&program).map_err(|e| format!("line {}: {}", e.line, e.msg))?;
    Ok(it.out)
}
