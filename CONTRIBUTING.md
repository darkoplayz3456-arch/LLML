# Contributing to LLML

Thank you for considering a contribution to the LLM Language! This guide explains how the interpreter is put together and how to add to it safely.

## Project layout

```
llml/
├── src/
│   ├── lexer.rs        # source text → tokens (numbers, strings, symbols, words)
│   ├── parser.rs       # tokens → AST (recursive descent + precedence climbing)
│   ├── ast.rs          # AST node definitions (Expr, Stmt)
│   ├── interp.rs       # tree-walking evaluator: statements, expressions, control flow
│   ├── value.rs        # runtime values: Value enum, ordered maps, tensors, models, display/equality
│   ├── builtins.rs     # global functions (len, sort, push, ...)
│   ├── modules/        # the 9 stdlib modules, one file each
│   ├── json.rs         # JSON parser/serializer (used by json, model, data modules)
│   ├── rng.rs          # xorshift64* generator shared by random/data/tensor
│   ├── repl.rs         # interactive shell
│   ├── lib.rs          # library entry points (compile, run_source)
│   └── main.rs         # CLI: run / repl / eval / version
├── tests/integration.rs  # 37+ end-to-end tests that run real LLML source
├── examples/             # runnable example programs (executed by CI!)
└── docs/                 # TUTORIAL, LANGUAGE_SPEC, STDLIB
```

**Data flow:** `source → lexer::lex → parser::parse → Vec<Stmt> → interp::Interp::run` → output collected in `Interp.out`.

## Setting up

```bash
git clone https://github.com/darkoplayz3456-arch/LLML.git
cd LLML
cargo build          # debug build, ~10s
cargo test           # the full integration suite
cargo run -- examples/01_hello.llm
```

Rust 1.70+ is required; there are no external dependencies, so nothing else to install.

## The golden rule: update tests and docs together

Every language feature and stdlib function must ship with:

1. **Tests** — add cases to `tests/integration.rs`. Tests run real LLML source through `run_source` and assert on the output, so they document behavior better than unit tests of internals.
2. **Docs** — new stdlib functions go into `docs/STDLIB.md`; new syntax goes into `docs/LANGUAGE_SPEC.md`; notable features get a mention in the README table and a line in `CHANGELOG.md`.
3. **An example when warranted** — if the feature shines in a small program, add it to an existing example or a new `examples/NN_name.llm` (CI runs every example; a failing example fails the build).

## Common tasks

### Add a stdlib function

1. Pick the module file in `src/modules/` (or `src/builtins.rs` for globals).
2. Follow the existing pattern — use the helpers in `src/modules/mod.rs`:

```rust
("abs_diff", Rc_fn(|a| {
    arity(a, 2, "math.abs_diff")?;                    // exact argument count
    let x = arg_num(a, 0, "math.abs_diff")?;          // typed argument extraction
    let y = arg_num(a, 1, "math.abs_diff")?;
    Ok(Value::Num((x - y).abs()))
})),
```

3. Add tests, update `docs/STDLIB.md`, add a CHANGELOG line.

### Add syntax

Syntax changes touch `src/parser.rs` (and usually `src/ast.rs` + `src/interp.rs`).

- Check the new word against `RESERVED` in `parser.rs` — reserving a word breaks existing programs that use it as a variable, so prefer contextual parsing where possible.
- Keep the English flavor: prefer a phrase (`is at least`) over a symbol unless the symbol is universally known.
- Give every syntax error a concrete hint — look at `parse_set` and `parse_bare_expr_stmt` for the standard of error message expected.
- Update the grammar in `docs/LANGUAGE_SPEC.md`.

### Add a statement or expression form

Add an `ast.rs` variant, parse it, execute it in `interp.rs` (`exec_stmt` for statements, `eval` for expressions), then extend `Flow` handling if it can break out of normal control flow (see how `Flow::Break`/`Return`/`Stop` propagate through loops, ifs and `attempt`).

## Error message standards

- Always include the line number.
- Name the construct: `expected 'to' in a set statement`, not `unexpected token`.
- When a value has the wrong type, say what was received: `expected a number, got a string`.
- When a name is unknown and a near-match exists, append `Did you mean 'x'?`.

## Testing standards

- Run `cargo test` before pushing; CI runs the suite on Linux, macOS and Windows and executes every example.
- Tests that need files should use `std::env::temp_dir()` subdirectories and clean up after themselves.
- Deterministic behavior (seeded RNG, model generation, ordered maps) is a feature — assert exact output whenever possible.

## Pull request checklist

- [ ] `cargo test` passes locally
- [ ] `cargo build` produces no new warnings
- [ ] Tests added for the change
- [ ] Docs updated (STDLIB.md / LANGUAGE_SPEC.md / README as applicable)
- [ ] CHANGELOG.md has an entry under the next version heading
- [ ] Error messages follow the standards above

## Versioning

LLML follows semantic versioning while pre-1.0: breaking language changes bump the minor version and are listed prominently in the changelog.

## License

By contributing, you agree that your contributions are licensed under the MIT License that covers this repository.
