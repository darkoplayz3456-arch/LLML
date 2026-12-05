# The LLML Standard Library Reference

**Version 0.1.0** — Every built-in function and every module function, with signatures, behavior and worked examples. All examples run as written — paste them into `llml repl` or a `.llm` file.

Conventions used below:

- `x: number` means the argument must be a number. Errors name the offending function: `math.sqrt(): expected a number, got a string`.
- Functions marked **pure** never touch the outside world; functions marked **I/O** read or write files or the clock.
- Unless stated otherwise, arguments are required. Optional arguments are shown with `?`.

---

## Table of contents

- [Global builtins](#global-builtins)
- [math](#math)
- [strings](#strings)
- [random](#random)
- [json](#json)
- [tensor](#tensor)
- [tokens](#tokens)
- [model](#model)
- [data](#data)
- [time](#time)

---

## Global builtins

Available everywhere without a module prefix.

### Output and input

| Function | Signature | Notes |
| --- | --- | --- |
| `say(...)` | any, any, ... | Prints values joined by spaces, then a newline. Also usable as a statement: `say x, y`. |
| `write(...)` | any, any, ... | Like `say` without the trailing newline. |
| `ask(prompt?)` | string → string | Prints the prompt, reads one line from stdin, gives it without the trailing newline. |

### Inspection

| Function | Signature | Notes |
| --- | --- | --- |
| `type(x)` | any → string | One of `number`, `string`, `boolean`, `nothing`, `list`, `map`, `function`, `module`, `tensor`, `model`. |
| `len(x)` | string/list/map/tensor → number | Characters, items, entries, or tensor element count. |
| `str(x)` | any → string | Human-readable form; whole numbers print without `.0`. |
| `assert(cond, msg?)` | any, string? | Raises `assertion failed: msg` unless `cond` is truthy. |

### Conversion

| Function | Signature | Notes |
| --- | --- | --- |
| `num(x)` | string/number/boolean → number | Parses text; raises on non-numeric text. |
| `int(x)` | number/string → number | Parses, then floors toward negative infinity. |
| `round(x, digits?)` | number → number | Half-even rounding to `digits` decimals (default 0). |
| `abs(x)`, `floor(x)`, `ceil(x)` | number → number | |
| `char(n)` | number → string | Unicode character with code `n`. |
| `code(s)` | string → number | Code of the first character. |

### Sequences

| Function | Signature | Notes |
| --- | --- | --- |
| `range(n)` / `range(a, b, step?)` | → list of numbers | `range(4)` = `[0, 1, 2, 3]`; `range(a, b)` is **inclusive** on both ends, matching loop semantics. |
| `min(...)`, `max(...)` | numbers or one list | |
| `sum(list-or-tensor-or-nums)` | → number | |
| `slice(x, start, end?)` | list/string → new list/string | `end` exclusive; negative indices supported. |
| `find(hay, needle)` | string/list → number | First index or `-1`. |
| `sort(list, descending?)` | → new list | All numbers or all strings. |
| `reverse(x)` | list/string → new value | |
| `join(list, sep)` | → string | Items rendered with `display` semantics. |
| `split(text, sep)` | → list of strings | Empty separator splits into characters. |
| `replace(text, search, replacement)` | → string | Replaces every occurrence. |
| `upper(s)`, `lower(s)`, `trim(s)` | → string | |

### Lists and maps (mutating)

| Function | Signature | Notes |
| --- | --- | --- |
| `push(list, v, ...)` | → the list | Appends. |
| `pop(list)` | → last item | Raises on empty. |
| `insert(list, i, v)` | → the list | Position `0..len` (end = append); negative `i` counts from the end. |
| `remove(list, i)` | → removed item | |
| `keys(map)` / `values(map)` | → list | In insertion order. |
| `has(map, key)` | → boolean | |
| `delete(map, key)` | → boolean | `true` if the key existed and was removed. |

---

## math

Numeric and statistical functions, including the activation functions used in neural networks. Constants: `math.pi`, `math.e`.

### Fundamentals

| Function | Signature | Example |
| --- | --- | --- |
| `math.sqrt(x)` | number → number | `math.sqrt(144)` → `12`; raises on negative input |
| `math.pow(b, e)` | (number, number) → number | `math.pow(2, 10)` → `1024` |
| `math.exp(x)` | number → number | |
| `math.ln(x)` | number → number | natural log, x > 0 |
| `math.log2(x)`, `math.log10(x)` | number → number | |
| `math.sin(x)`, `math.cos(x)`, `math.tan(x)` | number → number | radians |
| `math.clamp(x, lo, hi)` | → number | `math.clamp(99, 0, 10)` → `10` |

### Statistics

| Function | Signature | Notes |
| --- | --- | --- |
| `math.mean(nums)` | list/tensor/nums → number | |
| `math.median(nums)` | | middle value (average of two middles) |
| `math.variance(nums)`, `math.stdev(nums)` | | population statistics (÷ n); n ≥ 2 |
| `math.dot(u, v)`, `math.distance(u, v)` | | equal-length vectors |
| `math.normalize(v)` | → list | unit vector; raises on zero vector |

### Activations (pure)

| Function | Signature | Example |
| --- | --- | --- |
| `math.sigmoid(x)` | number → number | `math.sigmoid(0)` → `0.5` |
| `math.relu(x)` | number → number | `math.relu(-3)` → `0` |
| `math.softmax(nums)` | list/tensor → list | stable (max-subtracted); sums to 1 |

```llml
say math.softmax([1.0, 2.0, 3.0])
# [0.09003057317038046, 0.24472847105479764, 0.6652409557748218]
```

---

## strings

Text processing beyond the global builtins.

| Function | Signature | Example |
| --- | --- | --- |
| `strings.length(s)` | → number | character count (Unicode-safe) |
| `strings.upper(s)` / `lower` / `trim` | → string | |
| `strings.split(s, sep)` / `join(list, sep)` | | like globals; `sep` must not be empty |
| `strings.contains(s, sub)` / `starts_with` / `ends_with` | → boolean | |
| `strings.replace(s, from, to)` | → string | |
| `strings.words(s)` | → list | word tokens, punctuation as separate tokens |
| `strings.characters(s)` | → list | one-character strings |
| `strings.title_case(s)` | → string | `strings.title_case("hello big world")` → `Hello Big World` |
| `strings.pad_left(s, width, pad?)` / `pad_right` | → string | default pad is a space |
| `strings.repeat(s, n)` | → string | `strings.repeat("ab", 3)` → `ababab` |
| `strings.format(template, args...)` | → string | replaces each `{}` in order |
| `strings.slice(s, start, end?)` | → string | |
| `strings.find(s, sub)` | → number | first index or `-1` |
| `strings.char_at(s, i)` / `code_at(s, i)` | | negative `i` supported |
| `strings.from_code(n)` | → string | inverse of `code_at` |

```llml
say strings.format("{} has {} items", "cart", 3)   # cart has 3 items
```

---

## random

Deterministic pseudo-randomness (xorshift64*). **Seeded calls are reproducible** — same seed, same sequence — which makes tests and demos stable. The unseeded generator is initialized from the system clock.

| Function | Signature | Notes |
| --- | --- | --- |
| `random.seed(n)` | number | resets the generator deterministically |
| `random.integer(lo, hi)` | → number | uniform, **inclusive** on both ends, whole numbers |
| `random.number(lo, hi)` | → number | uniform float in `[lo, hi)` |
| `random.probability()` | → number | float in `[0, 1)` |
| `random.choice(list)` | → item | raises on empty list |
| `random.shuffle(list)` | → new list | Fisher–Yates |
| `random.sample(list, k)` | → new list | k distinct items; raises if k > len |
| `random.gaussian(mean?, sd?)` | → number | Box–Muller; defaults 0 and 1 |

```llml
random.seed(42)
say random.integer(1, 100)    # 15 — every run, forever
say random.sample([1, 2, 3, 4, 5], 3)
```

---

## json

JSON text ↔ LLML values. Objects become maps (insertion order preserved), arrays become lists, `null` becomes `nothing`.

| Function | Signature | Notes |
| --- | --- | --- |
| `json.parse(text)` | string → value | full JSON: nested objects/arrays, escapes, surrogate pairs; precise position in errors |
| `json.stringify(v)` | value → string | compact; tensors serialize as nested lists; `NaN`/`inf` → `null` |
| `json.pretty(v)` | value → string | 2-space indentation |
| `json.save(v, path)` **I/O** | | pretty-prints to a file |
| `json.load(path)` **I/O** | → value | |

Cannot serialize functions, modules or models — use `model.save` for models.

```llml
set v to json.parse("{\"a\": [1, 2], \"b\": true}")
say v.a[1]                    # 2
say json.stringify(v)         # {"a": [1, 2], "b": true}
```

---

## tensor

N-dimensional arrays of 64-bit floats with an explicit shape. Tensors are immutable by value (operations return new tensors) and serialize as nested lists.

### Construction

| Function | Signature | Notes |
| --- | --- | --- |
| `tensor.from(nested-lists)` | → tensor | shape inferred; ragged rows are errors |
| `tensor.zeros(shape)`, `tensor.ones(shape)`, `tensor.full(shape, v)` | list → tensor | shape is a list of positive whole dimensions |
| `tensor.random(shape)` | → tensor | uniform in `[0, 1)`, clock-seeded |

### Inspection

| Function | Signature | Example |
| --- | --- | --- |
| `tensor.shape(t)` | → list | `[2, 3]` |
| `tensor.size(t)` | → number | element count |
| `tensor.tolist(t)` | → nested lists | |
| `tensor.describe(t)` | → map | `shape`, `size`, `min`, `max`, `mean` |
| `t[i]` | 1-D tensors only | negative indices supported |

### Element-wise ops

| Function | Signature |
| --- | --- |
| `tensor.add(a, b)`, `tensor.sub(a, b)`, `tensor.mul(a, b)` | shapes must match |
| `tensor.scale(t, k)` | multiply by scalar |
| `tensor.relu(t)`, `tensor.sigmoid(t)` | activations |

### Linear algebra & reductions

| Function | Signature | Notes |
| --- | --- | --- |
| `tensor.matmul(a, b)` | (m,k)·(k,n) → (m,n) | 2-D only; clear error on mismatch |
| `tensor.transpose(t)` | 2-D | |
| `tensor.row(t, i)`, `tensor.col(t, j)` | 2-D → 1-D tensor | |
| `tensor.dot(u, v)`, `tensor.norm(t)` | | |
| `tensor.sum(t)`, `tensor.mean(t)`, `tensor.max(t)`, `tensor.min(t)` | → number | |
| `tensor.argmax(t)` | → number | first maximal index |
| `tensor.flatten(t)` | → list | |
| `tensor.reshape(t, shape)` | → tensor | element count must match |

```llml
set a to tensor.from([[1, 2], [3, 4]])
set b to tensor.from([[5, 6], [7, 8]])
say tensor.tolist(tensor.matmul(a, b))    # [[19, 22], [43, 50]]
```

---

## tokens

The tokenizer toolchain — the same conceptual pipeline real LLMs use: train a vocabulary on a corpus, encode text to ids, decode ids to text.

### Tokenizers

| Function | Signature | Notes |
| --- | --- | --- |
| `tokens.words(s)` | → list | runs of letters/digits/`'`/`-`; every other non-space character is its own token |
| `tokens.characters(s)` | → list | one-character strings |

### Vocabulary

| Function | Signature | Notes |
| --- | --- | --- |
| `tokens.train_vocab(text, size)` | → map | lowercases words, counts frequency, assigns ids 1..size-1 by (count desc, word asc); `<unk>` is always id 0 |
| `tokens.encode(text, vocab)` | → list of numbers | exact word match, then **greedy longest-prefix** subword fallback, then `<unk>` (or `-1` if the vocab lacks it) |
| `tokens.decode(ids, vocab)` | → string | joins with spaces; id `-1` renders `<unk>` |

```llml
set vocab to tokens.train_vocab("the cat sat on the mat the end", 6)
say vocab                        # {<unk>: 0, the: 1, cat: 2, end: 3, mat: 4, on: 5}
set ids to tokens.encode("the cat", vocab)
say ids                          # [1, 2]
say tokens.decode(ids, vocab)    # the cat
```

---

## model

Trainable models. Two model types ship in v0.1 — both fully deterministic, both savable/loadable as JSON:

- **`tiny-lm`** — a word-level bigram language model: learns `P(next word | current word)` from a corpus, generates by always taking the most likely next word (ties broken alphabetically).
- **`linear`** — least-squares linear regression `y = slope·x + intercept` with R² and mean squared error.

### Lifecycle

| Function | Signature | Notes |
| --- | --- | --- |
| `model.create(name, config?)` | → model | `config.type` is `"tiny-lm"` (default) or `"linear"` |
| `model.train(m, data)` | | tiny-lm: a string or list of strings; linear: `{xs: [...], ys: [...]}` of equal-length number lists. Retraining replaces old knowledge. |
| `model.loss(m)` | → number | tiny-lm: cross-entropy of observed bigrams; linear: MSE on the training data. Requires training. |
| `model.generate(m, prompt, max?)` | → string | tiny-lm only; deterministic; `max` defaults to 20 |
| `model.predict(m, x)` | → number/list | linear only; accepts a number or a list of numbers |
| `model.save(m, path)` **I/O** | | JSON checkpoint |
| `model.load(path)` **I/O** | → model | |
| `model.info(m)` | → map | tiny-lm: `name`, `type`, `trained`, `vocab_size`, `bigram_sources`, `total_tokens`, `loss`; linear: `name`, `type`, `trained`, `slope`, `intercept`, `mse`, `r2` |

```llml
set lm to model.create("wordy", {type: "tiny-lm"})
model.train(lm, ["the model learns language", "the model predicts the next word"])
say round(model.loss(lm), 3)
say model.generate(lm, "the", 5)

set fit to model.create("prices", {type: "linear"})
model.train(fit, {xs: [1, 2, 3, 4], ys: [2, 4, 6, 8]})
say model.predict(fit, 10)             # 20
say round(model.info(fit).r2, 3)       # 1
```

Design note: these models are deliberately small and deterministic — they teach the real ML workflow (train → loss → generate/predict → checkpoint) with zero dependencies. Larger architectures are on the roadmap (see README).

---

## data

Files, CSV, datasets and descriptive statistics.

### Text files

| Function | Signature | Notes |
| --- | --- | --- |
| `data.load_text(path)` **I/O** | → string | |
| `data.save_text(text, path)` **I/O** | | note the order: text first, path last |
| `data.append_text(text, path)` **I/O** | | creates the file if missing |
| `data.load_lines(path)` **I/O** | → list | trailing empty lines stripped |

### JSON files

| Function | Signature |
| --- | --- |
| `data.load_json(path)` **I/O** | → value |
| `data.save_json(v, path)` **I/O** | pretty-prints |

### CSV

| Function | Signature | Notes |
| --- | --- | --- |
| `data.load_csv(path)` **I/O** | → list of maps | header becomes keys; numeric-looking cells become numbers; quoted cells with commas are handled |
| `data.save_csv(rows, path)` **I/O** | | rows are maps; header is the union of keys in first-seen order |

### Datasets & statistics

| Function | Signature | Notes |
| --- | --- | --- |
| `data.head(rows, n)` | → list | |
| `data.shuffle(list)` | → new list | clock-seeded |
| `data.split_dataset(rows, ratio)` | → `[train, test]` | `ratio` is the train fraction (0–1); shuffles first |
| `data.summarize(nums)` | → map | `count`, `sum`, `mean`, `median`, `min`, `max`, `variance`, `stdev` |
| `data.list_files(path)` **I/O** | → list of names | sorted |

```llml
data.save_csv([{"name": "ada", "score": 99}], "team.csv")
set rows to data.load_csv("team.csv")
say rows[0].name                      # ada
say data.summarize([1, 2, 3, 4]).mean # 2.5
```

---

## time

| Function | Signature | Notes |
| --- | --- | --- |
| `time.now()` **I/O** | → map | `year`, `month`, `day`, `hour`, `minute`, `second`, `weekday`, `unix` (local time) |
| `time.unix()` **I/O** | → number | seconds since 1970-01-01 UTC |
| `time.clock_ms()` **I/O** | → number | millisecond timestamp — take two and subtract to time code |
| `time.iso(unix?)` **I/O** | → string | `2026-12-05 09:41:22` format; defaults to now |
| `time.sleep(ms)` **I/O** | | 0–60000 ms |

```llml
set t to time.now()
say t.weekday plus " " plus t.year
set started to time.clock_ms()
# ... work ...
say "took " plus (time.clock_ms() minus started) plus " ms"
```
