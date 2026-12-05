// main.rs — the llml command-line interface
use std::process::exit;

use llml::{compile, new_interp};

const VERSION: &str = env!("CARGO_PKG_VERSION");

const USAGE: &str = "\
LLML — the LLM Language

USAGE:
    llml run <file.llm>      Run an LLML program
    llml repl                Start the interactive shell
    llml eval <code>         Evaluate a one-line program
    llml version             Print the version
    llml help                Show this help

EXAMPLES:
    llml run hello.llm
    llml eval \"say 2 plus 3 times 4\"
    llml repl
";

fn run_file(path: &str) -> ! {
    let src = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: cannot read '{}': {}", path, e);
            exit(1);
        }
    };
    let program = match compile(&src) {
        Ok(p) => p,
        Err(msg) => {
            eprintln!("SyntaxError: {}", msg);
            exit(1);
        }
    };
    let mut it = new_interp();
    match it.run(&program) {
        Ok(()) => {
            print!("{}", it.out);
            exit(0);
        }
        Err(e) => {
            print!("{}", it.out);
            eprintln!("RuntimeError at line {}: {}", e.line, e.msg);
            exit(1);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("run") => match args.get(1) {
            Some(file) => run_file(file),
            None => {
                eprintln!("usage: llml run <file.llm>");
                exit(2);
            }
        },
        Some("repl") => llml::repl::repl(),
        Some("eval") => match args.get(1) {
            Some(code) => {
                let program = match compile(code) {
                    Ok(p) => p,
                    Err(msg) => {
                        eprintln!("SyntaxError: {}", msg);
                        exit(1);
                    }
                };
                let mut it = new_interp();
                match it.run(&program) {
                    Ok(()) => {
                        print!("{}", it.out);
                        exit(0);
                    }
                    Err(e) => {
                        print!("{}", it.out);
                        eprintln!("RuntimeError at line {}: {}", e.line, e.msg);
                        exit(1);
                    }
                }
            }
            None => {
                eprintln!("usage: llml eval \"<code>\"");
                exit(2);
            }
        },
        Some("version") | Some("--version") | Some("-v") => {
            println!("llml {} (the LLM Language)", VERSION);
        }
        Some("help") | Some("--help") | Some("-h") | None => {
            print!("{}", USAGE);
        }
        Some(other) => {
            // convenience: `llml file.llm` behaves like `llml run file.llm`
            if other.ends_with(".llm") || other.ends_with(".llml") {
                run_file(other);
            }
            eprintln!("unknown command '{}'\n\n{}", other, USAGE);
            exit(2);
        }
    }
}
