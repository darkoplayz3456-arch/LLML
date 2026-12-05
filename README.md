<div align="center">

<img src="assets/logo.svg" alt="LLML logo" width="180"/>

# LLML — the LLM Language

**A professional, English-syntax programming language for AI & LLM work — written in Rust, with zero dependencies.**

[![CI](https://github.com/darkoplayz3456-arch/LLML/actions/workflows/ci.yml/badge.svg)](https://github.com/darkoplayz3456-arch/LLML/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org)
[![Version](https://img.shields.io/badge/version-0.1.0-green.svg)](CHANGELOG.md)

[Quick start](#quick-start) · [Language tour](#a-30-second-tour) · [Tutorial](docs/TUTORIAL.md) · [Language spec](docs/LANGUAGE_SPEC.md) · [Standard library](docs/STDLIB.md) · [Contributing](CONTRIBUTING.md)

</div>

---

## Why LLML?

Most programming languages make you learn cryptic symbols before you can build anything. LLML takes the opposite path: the language itself reads like clear English, and the entire standard library is designed around the concepts that matter in AI and LLM development — **tokens, tensors, embeddings, models, training and generation**.

LLML is a real, complete language — not a toy config format. It has a hand-written lexer, a recursive-descent parser with full precedence, a tree-walking interpreter with closures-free but properly scoped function calls, deep equality, ordered maps, error handling with `attempt`/`recover`, and a REPL. The whole implementation is ~4,000 lines of dependency-free Rust that compiles in seconds to a single fast binary.

```llml
set lm to model.create("tiny", {type: "tiny-lm"})
model.train(lm, "the model learns language from data")
say model.generate(lm, "the", 8)
```

### What LLML gives you, out of the box

| Area | What's included |
| --- | --- |
| **Core language** | Variables, first-class functions, recursion, lists, ordered maps, N-D tensors, models, `if`/`else if`/`otherwise`, four loop forms, `attempt`/`recover` error handling, `break`/`continue` |
| **English syntax** | `set x to 10`, `repeat 3 times`, `if x is greater than 5 then`, `2 plus 3 times 4`, `x is a number`, `attempt ... recover as err ... end attempt` |
| **AI stdlib** | 9 modules: `math`, `strings`, `random`, `json`, `tensor`, `tokens`, `model`, `data`, `time` |
| **Tokenizer primitives** | Word/character tokenization, vocabulary training, encode → ids, decode → text |
| **Models** | `tiny-lm` (word-level bigram language model with deterministic generation) and `linear` (least-squares regression) — trainable, savable, loadable |
| **Tensor engine** | N-D tensors: shape/reshape, matmul, transpose, elementwise ops, relu, sigmoid, softmax, norms |
| **Tooling** | `llml run`, `llml repl`, `llml eval`, precise line-numbered error messages, friendly "did you mean" suggestions |

The `tiny-lm` and `linear` models in v0.1 are intentionally small, deterministic and educational — they teach the *shape* of real ML workflows (train → loss → generate/predict → save/load) without pretending to compete with PyTorch. See the [roadmap](#roadmap) for where the language is heading.

## Quick start

### Install

**Option 1 — build from source (recommended, takes ~30 seconds):**

```bash
git clone https://github.com/darkoplayz3456-arch/LLML.git
cd LLML
cargo build --release
# the binary is now at target/release/llml
./target/release/llml run examples/01_hello.llm
```

**Option 2 — install onto your PATH:**

```bash
cargo install --path .
llml run examples/01_hello.llm
```

**Option 3 — download a prebuilt binary** from the [releases page](https://github.com/darkoplayz3456-arch/LLML/releases) (Linux, macOS and Windows builds are published for every release).

There are no dependencies beyond Rust itself. No Python, no BLAS, no CUDA — the interpreter and the entire AI standard library are pure Rust.

### Run your first program

Save this as `hello.llm`:

```llml
set name to "LLML"
say "Hello from " plus name plus "!"

repeat with i from 1 to 5
    say "counting: " plus i
end repeat
```

Then run it:

```bash
llml run hello.llm
```

### Explore interactively

```text
$ llml repl
LLML 0.1.0 — the LLM Language
llml> 2 plus 3 times 4
→ 14
llml> "llml" is a string
→ true
llml> set v to {"model": "tiny", "loss": 0.42}
→ {"model": "tiny", "loss": 0.42}
llml> v.loss
→ 0.42
llml> exit
```

## A 30-second tour

**Variables and English operators**

```llml
set x to 10
increase x by 5
if x is greater than 10 and x is at most 20 then
    say "x is in range"
otherwise
    say "x is out of range"
end if
```

**Functions and recursion**

```llml
define fib with n:
    if n is less than 2 then
        give n
    end if
    give fib(n minus 1) plus fib(n minus 2)
end function

say fib(10)    # 55
```

**Lists, maps and loops**

```llml
set scores to [88, 92, 79]
set best to max(scores)
repeat with s in scores
    if s is best then
        say "top score: " plus s
    end if
end repeat

set meta to {"model": "tiny-lm", "epochs": 3}
say meta.model plus " for " plus meta.epochs plus " epochs"
```

**Tokenization — the raw material of LLMs**

```llml
set vocab to tokens.train_vocab("the cat sat on the mat the end", 6)
set ids to tokens.encode("the cat", vocab)
say ids                        # [1, 2]
say tokens.decode(ids, vocab)  # the cat
```

**Tensors and neural-network math**

```llml
set a to tensor.from([[1, 2], [3, 4]])
set b to tensor.from([[5, 6], [7, 8]])
say tensor.tolist(tensor.matmul(a, b))   # [[19, 22], [43, 50]]
say math.softmax([2.0, 1.0, 0.1])        # probabilities
```

**Train and use a language model**

```llml
set lm to model.create("wordy", {type: "tiny-lm"})
model.train(lm, ["the model learns language", "the model predicts the next word"])
say "loss: " plus round(model.loss(lm), 3)
say model.generate(lm, "the", 6)
model.save(lm, "checkpoints/wordy.json")
```

**Linear regression**

```llml
set m to model.create("prices", {type: "linear"})
model.train(m, {xs: [40, 55, 62, 75], ys: [120, 155, 172, 205]})
say round(model.predict(m, 95), 0)   # 243
```

**Robust programs with attempt/recover**

```llml
attempt
    say num("not a number") divided by 0
recover as err
    say "recovered: " plus err
end attempt
```

## The standard library at a glance

| Module | Purpose | Highlights |
| --- | --- | --- |
| `math` | Numbers & statistics | `sqrt`, `pow`, `mean`, `median`, `stdev`, `dot`, `normalize`, `sigmoid`, `relu`, `softmax`, `distance`, constants `pi`/`e` |
| `strings` | Text processing | `format`, `words`, `title_case`, `pad_left`, `starts_with`, `replace`, `characters` |
| `random` | Deterministic randomness | `seed`, `integer`, `number`, `choice`, `shuffle`, `sample`, `gaussian`, `probability` |
| `json` | JSON in/out | `parse`, `stringify`, `pretty`, `save`, `load` — ordered, round-trip safe |
| `tensor` | N-D arrays | `from`, `zeros`, `ones`, `matmul`, `transpose`, `reshape`, `relu`, `sigmoid`, `argmax`, `norm`, `describe` |
| `tokens` | Tokenization | `words`, `characters`, `train_vocab`, `encode`, `decode` |
| `model` | Trainable models | `create`, `train`, `generate`, `predict`, `loss`, `save`, `load`, `info` |
| `data` | Files & datasets | `load_csv`, `save_csv`, `load_json`, `save_json`, `load_text`, `save_text`, `split_dataset`, `summarize`, `head` |
| `time` | Clocks & timing | `now`, `unix`, `clock_ms`, `iso`, `sleep` |

Every function is documented with signatures and worked examples in [docs/STDLIB.md](docs/STDLIB.md).

## Documentation

| Document | Contents |
| --- | --- |
| [Tutorial](docs/TUTORIAL.md) | Learn LLML step by step, from `say "hello"` to training a language model — with exercises |
| [Language specification](docs/LANGUAGE_SPEC.md) | Full grammar (EBNF), semantics, scoping rules, error model |
| [Standard library reference](docs/STDLIB.md) | All 9 modules, every function, signatures and examples |
| [Contributing guide](CONTRIBUTING.md) | Architecture of the interpreter, how to add features, PR checklist |
| [Changelog](CHANGELOG.md) | Release history and roadmap |

## Examples

Eleven runnable programs live in [`examples/`](examples/) — each one is verified by the CI test suite:

1. [`01_hello.llm`](examples/01_hello.llm) — hello world
2. [`02_english_math.llm`](examples/02_english_math.llm) — English operators & branching
3. [`03_loops.llm`](examples/03_loops.llm) — FizzBuzz and the three loop forms
4. [`04_functions.llm`](examples/04_functions.llm) — functions, recursion, error recovery
5. [`05_lists_maps.llm`](examples/05_lists_maps.llm) — collections
6. [`06_text_tokens.llm`](examples/06_text_tokens.llm) — tokenization pipeline
7. [`07_json_work.llm`](examples/07_json_work.llm) — JSON in, JSON out
8. [`08_tensors.llm`](examples/08_tensors.llm) — tensor & neural-network math
9. [`09_tiny_llm.llm`](examples/09_tiny_llm.llm) — train & generate with a tiny language model
10. [`10_linear_fit.llm`](examples/10_linear_fit.llm) — least-squares regression
11. [`11_ai_pipeline.llm`](examples/11_ai_pipeline.llm) — a complete mini AI pipeline

Run any of them:

```bash
llml run examples/09_tiny_llm.llm
```

## Design principles

1. **Reads like English, runs like a language.** Keywords are chosen so a program reads aloud naturally: *set x to 10*, *repeat 3 times*, *if x is greater than 5 then*, *give the result*. Symbols are still there when you want them (`+`, `<`, `==`).
2. **LLM-native.** Tokenization, tensors, training and generation are first-class — not bolted on through external libraries.
3. **Deterministic by default.** `random` is seedable, models generate deterministically, maps preserve insertion order — programs are reproducible, which matters for teaching and testing.
4. **Errors that teach.** Every message carries a line number and, where possible, a concrete hint ("assignments use 'set x to value', not '='"). Unknown variables get "did you mean" suggestions.
5. **Zero dependencies.** The entire implementation is std-only Rust: `cargo build` just works, forever.
6. **Small and inspectable.** A motivated reader can understand the whole interpreter in an afternoon — the code is organized into `lexer → parser → ast → interpreter` with docs in [CONTRIBUTING.md](CONTRIBUTING.md).

## Roadmap

- **v0.2** — string interpolation, closures, `switch`-style `match` statements, file iteration, more tensor ops (conv, pooling)
- **v0.3** — a real tokenizer trainer (byte-pair encoding), a gradient-descent training loop with tensors, model evaluation metrics
- **v0.4** — a bytecode VM for speed, package manager (`llml install`), module imports from files
- **later** — a browser playground, LSP server for editors, transpilation to Python for interop with real ML frameworks

## Contributing

Contributions are very welcome — bug reports, new stdlib functions, examples, documentation and core features are all valuable. Start with [CONTRIBUTING.md](CONTRIBUTING.md), which explains the interpreter's architecture and includes a PR checklist. Good first issues are tagged `good first issue`.

## License

LLML is released under the [MIT License](LICENSE) — free to use, study, modify and ship.
