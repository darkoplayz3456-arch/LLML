# Changelog

All notable changes to LLML are documented in this file. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] — 2026-12-05

The first public release of LLML, the LLM Language: a professional, English-syntax programming language for AI & LLM work, written in dependency-free Rust.

### Added — core language

- English-flavored syntax: `set x to 10`, `set list[i] to v`, `set map.key to v`, `increase`/`decrease ... by`
- Both English and symbolic operators (`plus`/`+`, `divided by`/`/`, `is greater than`/`>`), with standard precedence and short-circuit `and`/`or`
- Type tests in natural language: `x is a number`, `x is not a list`
- Four loop forms: `repeat N times`, `repeat with i from a to b step s` (inclusive, auto-countdown), `repeat with x in collection`, `repeat while cond` — all with `break`/`continue` and a 10M-iteration safety cap
- Functions with English parameter lists (`define add with a and b:`), first-class function values, recursion with a depth limit, `give`/`return`
- Error handling: `attempt ... recover as err ... end attempt` and `raise`
- `stop`, `use` (module declaration), three comment styles (`#`, `//`, `note`)
- Values: numbers, strings with escapes, booleans, `nothing`, lists, insertion-ordered maps, N-D tensors, models, functions, modules
- Deep equality, Python-style truthiness, negative indexing, string/list repetition
- Line-numbered errors with concrete hints and case-insensitive "did you mean" suggestions

### Added — standard library (9 modules, zero dependencies)

- `math`: trigonometry, logs, statistics (`mean`, `median`, `stdev`, `variance`), vector ops (`dot`, `normalize`, `distance`), activations (`sigmoid`, `relu`, `softmax`), constants `pi`/`e`
- `strings`: `format`, `words`, `title_case`, `pad_left`/`pad_right`, `starts_with`/`ends_with`, `characters`, `char_at`/`code_at`/`from_code`
- `random`: seedable xorshift generator — `integer`, `number`, `probability`, `choice`, `shuffle`, `sample`, `gaussian`
- `json`: full parser (escapes, surrogate pairs) and ordered, round-trip-safe serializer; `save`/`load` to files
- `tensor`: N-D tensors — `from`/`zeros`/`ones`/`full`/`random`, `matmul`, `transpose`, `reshape`, `row`/`col`, elementwise ops, `relu`/`sigmoid`, reductions, `argmax`, `norm`, `describe`
- `tokens`: word/character tokenizers, `train_vocab` (frequency-ranked, `<unk>` id 0), greedy longest-prefix `encode`, `decode`
- `model`: `tiny-lm` (bigram word language model with cross-entropy loss and deterministic generation) and `linear` (least-squares regression with R²/MSE); `train`, `generate`, `predict`, `loss`, `info`, JSON `save`/`load`
- `data`: text/CSV/JSON file I/O, `split_dataset`, `shuffle`, `head`, `summarize`, `list_files`
- `time`: `now` (calendar fields), `unix`, `clock_ms`, `iso`, `sleep`

### Added — tooling

- `llml run <file>`, `llml repl` (multi-line aware, expression echo), `llml eval "<code>"`, `llml version`
- 11 runnable examples, executed in CI
- 37 integration tests covering the language, every module, file round-trips, error behavior and all examples
- CI workflow building and testing on Linux, macOS and Windows
- Documentation suite: README, step-by-step TUTORIAL, normative LANGUAGE_SPEC, complete STDLIB reference, CONTRIBUTING guide

### Notes

- The `tiny-lm` and `linear` models are intentionally small, deterministic and educational; they demonstrate the full ML workflow (train → loss → generate/predict → checkpoint) without external dependencies. Larger architectures are planned (see the README roadmap).
- Maps preserve insertion order everywhere: iteration, `keys`/`values`, JSON serialization and display.
- Built-in limits (recursion 100, loops 10M, JSON depth 64, `time.sleep` ≤ 60 s) turn hangs into explainable errors.

## [Unreleased]

### Planned

- v0.2: string interpolation, closures, `match` statements, file iteration, more tensor ops
- v0.3: byte-pair-encoding tokenizer trainer, tensor-based gradient descent training loop, evaluation metrics
- v0.4: bytecode VM, package manager, file-based module imports
