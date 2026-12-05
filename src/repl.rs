// repl.rs — interactive LLML shell
use std::io::Write;

use crate::ast::Stmt;
use crate::value::repr;
use crate::{compile, new_interp};

fn is_incomplete(msg: &str) -> bool {
    msg.contains("reached end of input") || msg.contains("unterminated string")
}

pub fn repl() -> ! {
    println!("LLML {} — the LLM Language", env!("CARGO_PKG_VERSION"));
    println!("Type an expression to see its value, or 'exit' to quit. Multi-line blocks close with 'end ...'.");
    let mut it = new_interp();
    let mut buffer = String::new();
    loop {
        let prompt = if buffer.is_empty() { "llml> " } else { "....> " };
        print!("{}", prompt);
        let _ = std::io::stdout().flush();
        let mut line = String::new();
        if std::io::stdin().read_line(&mut line).unwrap_or(0) == 0 {
            println!();
            std::process::exit(0);
        }
        if buffer.is_empty() && line.trim() == "exit" {
            std::process::exit(0);
        }
        buffer.push_str(&line);
        let src = buffer.clone();
        match compile(&src) {
            Err(msg) => {
                if is_incomplete(&msg) {
                    continue; // wait for the rest of the block
                }
                buffer.clear();
                println!("SyntaxError: {}", msg);
            }
            Ok(program) => {
                buffer.clear();
                let was_expr = matches!(program.last(), Some(Stmt::ExprStmt { .. }));
                it.last_expr = None;
                match it.run(&program) {
                    Ok(()) => {
                        print!("{}", it.out);
                        it.out.clear();
                        if was_expr {
                            if let Some(v) = &it.last_expr {
                                println!("→ {}", repr(v));
                            }
                        }
                    }
                    Err(e) => {
                        print!("{}", it.out);
                        it.out.clear();
                        println!("RuntimeError at line {}: {}", e.line, e.msg);
                    }
                }
            }
        }
    }
}
