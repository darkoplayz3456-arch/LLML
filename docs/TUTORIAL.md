# The LLML Tutorial

*Learn the LLM Language from your first `say` to training a language model.*

Welcome to LLML. This tutorial walks you through the whole language in small, hands-on steps. Type each snippet into a file and run it with `llml run file.llm`, or paste it straight into `llml repl` and watch it work. Nothing here needs installing beyond the LLML binary itself — everything ships with the language.

By the end you will have written a complete AI pipeline: you will tokenize text, build a vocabulary, train a language model, generate text from it, and fit a regression model — all in LLML.

---

## Table of contents

1. [Running programs](#1-running-programs)
2. [Saying things: your first program](#2-saying-things-your-first-program)
3. [Variables and English arithmetic](#3-variables-and-english-arithmetic)
4. [Making decisions with if](#4-making-decisions-with-if)
5. [Loops, three ways](#5-loops-three-ways)
6. [Functions](#6-functions)
7. [Lists](#7-lists)
8. [Maps](#8-maps)
9. [Strings and text](#9-strings-and-text)
10. [When things go wrong: attempt and recover](#10-when-things-go-wrong-attempt-and-recover)
11. [JSON](#11-json)
12. [Files and CSV data](#12-files-and-csv-data)
13. [Tokenization: how LLMs read text](#13-tokenization-how-llms-read-text)
14. [Tensors: the language of deep learning](#14-tensors-the-language-of-deep-learning)
15. [Training your first language model](#15-training-your-first-language-model)
16. [Regression: predicting numbers](#16-regression-predicting-numbers)
17. [Putting it all together](#17-putting-it-all-together)
18. [Where to go next](#18-where-to-go-next)

---

## 1. Running programs

LLML programs live in files ending in `.llm`. Run one from your terminal:

```bash
llml run hello.llm
```

You can also try code instantly in the interactive shell:

```bash
llml repl
```

The REPL evaluates one line at a time and prints the value of bare expressions — it is the fastest way to experiment with everything in this tutorial. For a one-off calculation there is `llml eval "2 plus 3"`.

**Exercise 1.1** — Start `llml repl`, evaluate `6 times 7`, then `exit`.

---

## 2. Saying things: your first program

The `say` statement prints a value and moves to a new line:

```llml
say "Hello, LLM Language!"
say 42
say true
```

Output:

```text
Hello, LLM Language!
42
true
```

`write` prints without the newline, which lets you build a line piece by piece:

```llml
write "loading model"
write "..."
say " done"
```

```text
loading model... done
```

`say` can take several values separated by commas, joined with spaces:

```llml
say "epoch", 1, "loss", 0.52
```

```text
epoch 1 loss 0.52
```

Comments come in two flavors — a `#` symbol, or the plain-English `note`:

```llml
# a classic comment
note a sentence-style comment, everything until the end of the line is ignored
say "comments are free"
```

**Exercise 2.1** — Write a program that prints your name and three things you want to build with LLML.

---

## 3. Variables and English arithmetic

Create variables with `set ... to ...`:

```llml
set price to 250
set discount to 0.2
set total to price minus price times discount
say total
```

```text
200
```

Arithmetic works with both symbols and English words:

| Symbol | English | Meaning |
| --- | --- | --- |
| `+` | `plus` | addition (also joins strings) |
| `-` | `minus` | subtraction |
| `*` | `times` | multiplication |
| `/` | `divided by` | division |
| `%` | `mod` / `modulo` | remainder |

Standard precedence applies: `times` binds tighter than `plus`, so `2 plus 3 times 4` is `14`, not `20`. Use parentheses to override: `(2 plus 3) times 4` is `20`.

Two handy shortcuts:

```llml
set score to 0
increase score by 10
decrease score by 3
say score
```

```text
7
```

Comparisons also read like English:

```llml
say 10 is greater than 5      # true
say 10 is at least 10         # true (inclusive)
say 10 is at most 9           # false
say 10 is not 7               # true
say "apple" is less than "banana"   # true (alphabetical)
say 5 is a number             # true
say "hi" is a string          # true
```

Logic uses `and`, `or`, `not`:

```llml
say true and not false      # true
say false or true           # true
```

A note on numbers: LLML has one number type. Whole numbers display without a decimal point (`5`, not `5.0`), and fractions display naturally (`3.5`). Division always produces the exact result — `7 divided by 2` is `3.5` — and `mod` gives the remainder.

**Exercise 3.1** — Compute the area of a 12.5 × 4 room, then the perimeter. Print both.

---

## 4. Making decisions with if

The `if` statement reads as a sentence and always closes with `end if`:

```llml
set temperature to 31

if temperature is greater than 30 then
    say "stay inside, it is hot"
else if temperature is greater than 20 then
    say "perfect weather"
otherwise
    say "bring a jacket"
end if
```

```text
stay inside, it is hot
```

You can chain as many `else if` branches as you need; LLML evaluates the conditions top to bottom and runs the first one that is true. `otherwise` is the fallback that runs when nothing matched.

Conditions accept any expression; several values are treated as *false*: `false`, `nothing`, `0`, the empty string `""`, and empty collections. Everything else is true.

Membership checks work naturally:

```llml
set banned to ["spam", "abuse"]
set word to "spam"
if word in banned then
    say word plus " is not allowed"
end if
```

**Exercise 4.1** — Write a grade calculator: given a score of 0–100, print A (≥90), B (≥80), C (≥70) or F.

---

## 5. Loops, three ways

**Count repetitions** with `repeat N times`:

```llml
repeat 3 times
    say "training epoch"
end repeat
```

**Count through a range** with `repeat with i from a to b` — both ends are included, and `step` controls the stride:

```llml
repeat with i from 1 to 5
    say i
end repeat

repeat with i from 10 to 2 step -2
    say i
end repeat
```

```text
1
2
3
4
5
10
8
6
4
2
```

If `from` is larger than `to`, LLML counts down automatically — no negative step needed.

**Walk a collection** with `repeat with x in ...`:

```llml
set losses to [0.9, 0.7, 0.5, 0.4]
repeat with loss in losses
    say "loss: " plus loss
end repeat
```

Two escape hatches: `break` leaves the loop immediately, `continue` skips to the next iteration:

```llml
repeat with i from 1 to 100
    if i times i is greater than 50 then
        say "first square above 50 is " plus i
        break
    end if
end repeat
```

```text
first square above 50 is 8
```

Finally, `repeat while` runs as long as a condition holds — use it when you don't know the iteration count in advance:

```llml
set value to 1
repeat while value is less than 100
    increase value by value
end repeat
say value
```

```text
128
```

Safety note: every LLML loop is capped at 10,000,000 iterations, so a mistaken infinite loop stops with a clear error instead of hanging your machine.

**Exercise 5.1** — Print the 12-times table as `n x 12 = result` for n from 1 to 12.

---

## 6. Functions

Define functions with `define`, pass parameters joined by `and`, and return results with `give`:

```llml
define greet with name:
    give "Hello, " plus name plus "!"
end function

say greet("Ada")
```

```text
Hello, Ada!
```

Multiple parameters are joined with `and` — a nice touch that keeps signatures readable:

```llml
define power with base and exponent:
    set result to 1
    repeat exponent times
        set result to result times base
    end repeat
    give result
end function

say power(2, 10)
```

```text
1024
```

Functions are values: pass them around, store them in lists, and — most importantly — recurse:

```llml
define fact with n:
    if n is at most 1 then
        give 1
    end if
    give n times fact(n minus 1)
end function

say fact(10)
```

```text
3628800
```

Recursion depth is capped at 100 so a missing base case fails fast with a clear message instead of crashing.

Functions can also *raise* errors, which callers catch with `attempt` — we'll meet that in section 10.

**Exercise 6.1** — Write `is_prime with n` that gives `true` or `false`, then use it in a loop to print the first 10 primes.

---

## 7. Lists

Lists hold ordered values. Create them with square brackets:

```llml
set steps to [100, 200, 300]
set mixed to [1, "two", true]
say steps
say steps[0]
say steps[-1]      # negative indexes count from the end
```

```text
[100, 200, 300]
100
300
```

Grow, shrink and transform:

```llml
set queue to []
push(queue, "a", "b")
say pop(queue)         # b
say len(queue)         # 1

set nums to [3, 1, 2]
say sort(nums)         # [1, 2, 3]
say sort(nums, true)   # [3, 2, 1] (descending)
say reverse(nums)
say sum(nums)
say slice(nums, 0, 2)  # [3, 1]

set combined to [1, 2] plus [3, 4]   # [1, 2, 3, 4]
```

Build lists with loops — the standard pattern for generating data:

```llml
set squares to []
repeat with i from 1 to 5
    push(squares, i times i)
end repeat
say squares
```

```text
[1, 4, 9, 16, 25]
```

The `range` builtin generates number sequences quickly: `range(4)` gives `[0, 1, 2, 3]`, and `range(1, 5)` gives `[1, 2, 3, 4, 5]` (inclusive, matching loop behavior).

**Exercise 7.1** — Generate the first 15 Fibonacci numbers into a list with a loop (no recursion), then print them with `join`.

---

## 8. Maps

Maps pair keys with values and remember the order you inserted them — perfect for configs, records and results:

```llml
set config to {"model": "tiny-lm", "epochs": 3, "shuffle": true}
say config.model          # dot access
say config["epochs"]      # index access — same thing
say keys(config)
say values(config)
```

```text
tiny-lm
3
["model", "epochs", "shuffle"]
["tiny-lm", 3, true]
```

Update and inspect:

```llml
set config.epochs to 10
set config["lr"] to 0.01
say has(config, "lr")        # true
say delete(config, "shuffle")  # true (and removes it)
say config
```

```text
{model: tiny-lm, epochs: 10, lr: 0.01}
```

Missing keys are an error (not a silent `nothing`) — LLML prefers mistakes to be loud:

```llml
attempt
    say config.missing
recover as err
    say err
end attempt
```

**Exercise 8.1** — Build a map of three friends to their ages, then loop over `keys` to print `name is age years old`.

---

## 9. Strings and text

Strings use double quotes (single quotes also work) and join with `plus`:

```llml
set first to "large"
set second to "language"
say first plus " " plus second plus " model"
```

```text
large language model
```

The global builtins cover the everyday work:

```llml
say upper("quiet")            # QUIET
say lower("LOUD")             # loud
say trim("  padded  ")        # padded
say len("tokens")             # 6
say replace("cat", "a", "o")  # cot
say find("hello world", "world")  # 6
say slice("hello", 1, 4)      # ell
say split("a,b,c", ",")       # ["a", "b", "c"]
say join(["x", "y"], "-")     # x-y
```

The `strings` module goes further:

```llml
say strings.format("{} trained for {} epochs", "tiny-lm", 3)
say strings.title_case("hello big world")
say strings.pad_left("7", 3, "0")    # 007
say strings.words("Hello, world!")   # ["Hello", ",", "world", "!"]
say strings.starts_with("llml", "ll")  # true
```

```text
tiny-lm trained for 3 epochs
Hello Big World
007
["Hello", ",", "world", "!"]
true
```

Note how `strings.words` splits text into *tokens* — including punctuation. That is exactly the raw material LLM tokenizers work with, and section 13 builds on it.

**Exercise 9.1** — Write a function `shout with text` that uppercases it, adds three exclamation marks, and prints it. Use `strings.format` in your solution.

---

## 10. When things go wrong: attempt and recover

Real programs meet bad input, missing files and impossible math. LLML's answer is `attempt`/`recover`:

```llml
attempt
    say 10 divided by 0
recover as err
    say "recovered: " plus err
end attempt
```

```text
recovered: division by zero
```

Everything between `attempt` and `recover` runs normally; if a runtime error occurs, execution jumps into the `recover` block with the error message bound to the name you chose. After the block, the program continues — no crash.

You can raise your own errors:

```llml
define divide with a and b:
    if b is 0 then
        raise "cannot divide by zero"
    end if
    give a divided by b
end function

attempt
    say divide(9, 3)
    say divide(1, 0)
recover as err
    say "caught: " plus err
end attempt
```

```text
3
caught: cannot divide by zero
```

Use `assert` to document assumptions that should never break:

```llml
assert(len([1, 2]) is 2, "list changed size")
```

**Exercise 10.1** — Write `safe_parse with text` that gives the number inside `text`, or gives `-1` if the text is not a number — using `attempt`.

---

## 11. JSON

Configs, API payloads and model checkpoints all speak JSON, and LLML speaks it natively with ordered, round-trip-safe encoding:

```llml
set payload to json.parse("{\"model\": \"tiny\", \"acc\": 0.93, \"tags\": [\"a\", \"b\"]}")
say payload.model
say payload.tags[0]
say json.stringify(payload)
```

```text
tiny
a
{"model": "tiny", "acc": 0.93, "tags": ["a", "b"]}
```

Build values as ordinary maps and lists, then serialize:

```llml
set result to {}
set result.model to "tiny-lm"
set result.accuracy to 0.973
say json.pretty(result)
```

```text
{
  "model": "tiny-lm",
  "accuracy": 0.973
}
```

Persist and reload:

```llml
json.save(result, "result.json")
set loaded to json.load("result.json")
say loaded.accuracy
```

**Exercise 11.1** — Parse `[{"name": "ada", "score": 99}, {"name": "grace", "score": 88}]` and print the name of the highest scorer.

---

## 12. Files and CSV data

The `data` module reads and writes text, CSV and JSON files:

```llml
data.save_text("line one\nline two\n", "notes.txt")
say len(data.load_lines("notes.txt"))      # 2
data.append_text("line three\n", "notes.txt")
say len(data.load_lines("notes.txt"))      # 3
```

CSV comes back as a list of maps, one per row, keyed by the header — numbers are parsed automatically:

```llml
data.save_csv([{"name": "ada", "score": 99}, {"name": "grace", "score": 88}], "team.csv")
set rows to data.load_csv("team.csv")
say rows[0].name
say rows[1].score is a number
```

```text
ada
true
```

Then slice and summarize datasets:

```llml
say data.head(rows, 1)                     # first row
set split to data.split_dataset(rows, 0.5) # [train, test] as a 2-item list
say len(split[0])

set stats to data.summarize([1, 2, 3, 4])
say stats.mean plus " ± " plus round(stats.stdev, 2)
```

```text
2.5 ± 1.11
```

**Exercise 12.1** — Save a 5-row CSV of cities and populations, load it back, and print the largest population with `max`.

---

## 13. Tokenization: how LLMs read text

Before a model can learn from text, the text becomes *tokens* — small pieces with numeric ids. LLML ships the whole pipeline:

```llml
set text to "the cat sat on the mat the end"

# 1. train a vocabulary: most frequent words get the smallest ids
set vocab to tokens.train_vocab(text, 6)
say vocab
```

```text
{<unk>: 0, the: 1, cat: 2, end: 3, mat: 4, on: 5}
```

The vocabulary maps tokens to ids; id 0 is reserved for `<unk>` ("unknown") — anything the vocabulary has never seen. Now encode and decode:

```llml
set ids to tokens.encode("the cat", vocab)
say ids                          # [1, 2]
say tokens.decode(ids, vocab)    # the cat
```

Unknown words become `<unk>`:

```llml
say tokens.encode("the dog", vocab)   # [1, 0] — dog is unknown
```

Tokenize at word and character level:

```llml
say tokens.words("I like LLMs!")        # ["I", "like", "LLMs", "!"]
say tokens.characters("hi")             # ["h", "i"]
```

This mirrors how real tokenizers work: learn a vocabulary from a corpus, map text to id sequences, feed ids to the model. The ids you just produced are exactly what section 15's model consumes.

**Exercise 13.1** — Train a vocabulary of size 10 on your favorite sentence, encode it, decode it, and confirm you got your words back.

---

## 14. Tensors: the language of deep learning

Tensors are N-dimensional arrays of numbers — the universal data structure of machine learning. LLML tensors carry a shape and flat data:

```llml
set a to tensor.from([[1, 2], [3, 4]])
say tensor.shape(a)     # [2, 2]
say tensor.size(a)      # 4
say tensor.tolist(a)    # [[1, 2], [3, 4]]
```

Element-wise math and the matrix product:

```llml
set b to tensor.ones([2, 2])
say tensor.tolist(tensor.add(a, b))    # [[2, 3], [4, 5]]
say tensor.tolist(tensor.scale(a, 10)) # [[10, 20], [30, 40]]
say tensor.tolist(tensor.matmul(a, tensor.transpose(a)))  # [[5, 11], [11, 25]]
```

Activations — the non-linear glue of neural networks:

```llml
say tensor.tolist(tensor.relu(tensor.from([-2, 0, 3])))     # [0, 0, 3]
say tensor.tolist(tensor.sigmoid(tensor.from([0, 1])))      # [0.5, 0.7310585786300049]
say math.softmax([2.0, 1.0, 0.1])   # the last layer of every classifier
```

Reductions:

```llml
say tensor.mean(a)          # 2.5
say tensor.argmax(tensor.from([4, 9, 2]))   # 1
say tensor.norm(tensor.from([3, 4]))        # 5
```

`reshape` reinterprets the same numbers in a new shape (element count must match), and `describe` gives a summary map:

```llml
set t to tensor.from([1, 2, 3, 4])
say tensor.tolist(tensor.reshape(t, [2, 2]))
say tensor.describe(t).mean
```

**Exercise 14.1** — Compute `matmul` of a `[2, 3]` and a `[3, 2]` tensor of your choice; confirm the result shape is `[2, 2]`.

---

## 15. Training your first language model

Now the headline act: LLML ships a tiny, deterministic language model — `tiny-lm` — that learns word-pair statistics from a corpus and generates text one word at a time. The workflow is the real ML workflow: create → train → measure loss → generate → save/load.

```llml
set corpus to [
    "the model learns language from data",
    "the model predicts the next word",
    "language is data and the data is language"
]

set lm to model.create("wordy", {type: "tiny-lm"})
model.train(lm, corpus)

say model.info(lm).vocab_size
say round(model.loss(lm), 3)
say model.generate(lm, "the", 6)
```

What just happened:

- `model.create` made an untrained `tiny-lm`.
- `model.train` read every sentence, built a word vocabulary, and counted how often each word follows each other word (bigram counts).
- `model.loss` reports the average negative log-probability of the learned word transitions — the same cross-entropy number real LLMs optimize, just over a toy model. Smaller means the model predicts the corpus better.
- `model.generate` starts from your prompt's last word and repeatedly picks the most likely next word, deterministically — same input, same output, every time.

Save the trained model and revive it later:

```llml
model.save(lm, "wordy.json")
set revived to model.load("wordy.json")
say model.generate(revived, "language", 4)
```

Try your own corpus: train on song lyrics or product reviews and watch what the model learns to say. The model is small on purpose — it teaches the workflow, and section 17 shows how the same skeleton hosts real computation.

**Exercise 15.1** — Train a model on five sentences about your favorite hobby and generate 8 words from a prompt. Which prompt words give the most coherent output?

---

## 16. Regression: predicting numbers

The second built-in model, `linear`, fits a straight line by least squares — the smallest useful machine-learning model, and the honest way to feel what "training" means:

```llml
set m to model.create("prices", {type: "linear"})

# square meters -> price in thousands
set xs to [40, 55, 62, 75, 88]
set ys to [120, 155, 172, 205, 244]

model.train(m, {xs: xs, ys: ys})

say round(model.info(m).slope, 2)     # fitted: price ≈ slope × size + intercept
say round(model.info(m).r2, 3)        # 1.0 = perfect fit
say round(model.predict(m, 95), 0)
```

`r2` (R-squared) measures how much of the variation the line explains — closer to 1 is better. `model.loss` gives the mean squared error. Predictions accept single numbers or whole lists.

**Exercise 16.1** — Fit a line to heights and weights of five people. What does the slope mean physically?

---

## 17. Putting it all together

The final program of this tutorial is a complete mini AI pipeline — dataset, vocabulary, featurizer, trained model, predictions and report — the same skeleton every serious ML project uses. The full annotated version lives in [`examples/11_ai_pipeline.llm`](../examples/11_ai_pipeline.llm); here is the heart of it:

```llml
use tokens, model, data

set reviews to [
    "great movie loved it fun",
    "wonderful story and great acting",
    "fun and wonderful loved it",
    "terrible movie boring and slow",
    "boring terrible could not finish",
    "slow boring and terrible"
]
set labels to [1, 1, 1, 0, 0, 0]   # 1 = positive, 0 = negative

define sentiment_score with text:
    set pos to 0
    set neg to 0
    repeat with w in strings.words(text)
        if w in ["great", "loved", "fun", "wonderful"] then
            increase pos by 1
        end if
        if w in ["terrible", "boring", "slow"] then
            increase neg by 1
        end if
    end repeat
    give (pos minus neg) divided by len(strings.words(text))
end function

set features to []
repeat with r in reviews
    push(features, sentiment_score(r))
end repeat

set clf to model.create("sentiment", {type: "linear"})
model.train(clf, {xs: features, ys: labels})
say "r2: " plus round(model.info(clf).r2, 3)

say round(model.predict(clf, sentiment_score("great and fun")), 2)   # positive
say round(model.predict(clf, sentiment_score("boring and slow")), 2) # negative
```

```text
r2: 0.955
1.09
-0.05
```

Read it again and notice: tokenize → featurize → train → evaluate → predict. You just wrote the full loop of applied machine learning in a language that reads like the sentences describing it.

**Exercise 17.1** — Extend the pipeline: add six more reviews with labels, retrain, and find one review the model gets wrong. What feature would fix it?

---

## 18. Where to go next

- **Read the [language specification](LANGUAGE_SPEC.md)** for the complete grammar, scoping rules and every operator.
- **Skim the [standard library reference](STDLIB.md)** — you will keep discovering useful functions.
- **Work through the [examples](../examples/)** — each one is a standalone, runnable lesson.
- **Break things on purpose.** In the REPL, try `say 1 divided by 0`, unknown variables, wrong types — LLML's error messages are designed to teach you the language while correcting you.

Happy building — and welcome to the LLM Language.
