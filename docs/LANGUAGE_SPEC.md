# The LLML Language Specification

**Version 0.1.0** — This document defines the syntax and semantics of LLML, the LLM Language. It is the normative reference for implementers and the authority for resolving disputes about what a program means.

---

## Table of contents

1. [Conventions](#1-conventions)
2. [Lexical structure](#2-lexical-structure)
3. [Grammar](#3-grammar)
4. [Values and types](#4-values-and-types)
5. [Evaluation semantics](#5-evaluation-semantics)
6. [Scoping](#6-scoping)
7. [Errors](#7-errors)
8. [Limits](#8-limits)

---

## 1. Conventions

The key words **must**, **should** and **may** are to be read as in RFC 2119. Grammar productions are written in EBNF, where `{ X }` means zero or more repetitions, `[ X ]` means optional, and `|` separates alternatives.

Programs are UTF-8 text. Line numbers reported in errors are 1-based and count physical lines of the source file.

## 2. Lexical structure

### 2.1 Whitespace and comments

Spaces, tabs and newlines separate tokens and carry no other meaning — statements do not require newline terminators, and expressions may span lines.

Three comment forms exist, each running to the end of the line:

```
# hash comment
// slash comment
note an English sentence used as a comment
```

`note` is a reserved word; it begins a comment whenever it would otherwise be an identifier token.

### 2.2 Identifiers and reserved words

```
identifier   = ( alphabetic | "_" ) , { alphanumeric | "_" } ;
```

Identifiers are case-sensitive. The following words are **reserved** and cannot be used as variable, function or parameter names:

```
set to if then else otherwise end repeat times while define with give return
attempt recover as use break continue stop raise true false nothing from in
step by and or not is note function increase decrease plus minus divided mod
modulo greater less than least most equal contains
```

`a`, `an`, `say`, `write` and `ask` are **not** reserved: `a`/`an` are resolved contextually after `is` (§3.6), and `say`/`write`/`ask` are built-in functions that may be shadowed like any other name.

### 2.3 Literals

```
number    = digit , { digit } , [ "." , digit , { digit } ] ;
string    = '"' , { any-char | escape } , '"' | "'" , { any-char | escape } , "'" ;
escape    = "\\" , ( "n" | "t" | "r" | '"' | "'" | "\\" ) ;
boolean   = "true" | "false" ;
nothing   = "nothing" ;
```

Numbers are 64-bit floating point. Strings support `\n` (newline), `\t` (tab), `\r` (carriage return), `\"`, `\'` and `\\`; any other escaped character stands for itself.

### 2.4 Symbols and operator words

The punctuation tokens are `( ) [ ] { } , : . + - * / % < > <= >= == != =`. For LLML's English flavor, `=` is accepted as an alias of `==` inside expressions, and the following identifier-shaped tokens act as operators:

| Word(s) | Symbol | Meaning |
| --- | --- | --- |
| `plus` | `+` | add / concatenate |
| `minus` | `-` | subtract |
| `times` | `*` | multiply / repeat |
| `divided by` | `/` | divide |
| `mod`, `modulo` | `%` | remainder (sign follows the divisor) |
| `and`, `or`, `not` | | logical operators |
| `is` / `is not` | `==` / `!=` | equality |
| `is greater than`, `is less than` | `>`, `<` | comparison |
| `is at least`, `is at most` | `>=`, `<=` | inclusive comparison |
| `is equal to` | `==` | equality |
| `is a <type>`, `is an <type>` | | type test |
| `in` | | membership |
| `contains` | | membership with operands swapped |

## 3. Grammar

### 3.1 Program structure

```
program      = { statement } ;
```

A program is a sequence of statements. Function definitions may appear at the top level; defining a function inside another function is an error.

### 3.2 Statements

```
statement    = set-stmt | incdec-stmt | say-stmt | if-stmt | repeat-stmt
             | define-stmt | give-stmt | attempt-stmt | raise-stmt | use-stmt
             | break-stmt | continue-stmt | stop-stmt | expr-stmt ;

set-stmt     = "set" , lvalue , "to" , expression ;
lvalue       = identifier | index-expr | field-expr ;

incdec-stmt  = ( "increase" | "decrease" ) , lvalue , "by" , expression ;

say-stmt     = "say" , expression , { "," , expression }
             | "write" , expression , { "," , expression } ;

if-stmt      = "if" , expression , "then" , block ,
               { "else" , "if" , expression , "then" , block } ,
               [ ( "otherwise" | "else" ) , block ] ,
               "end" , [ "if" ] ;
block        = { statement } ;

repeat-stmt  = "repeat" , ( range-form | in-form | while-form | times-form ) ,
               "end" , [ "repeat" ] ;
range-form   = "with" , identifier , "from" , expression , "to" , expression ,
               [ "step" , expression ] , block ;
in-form      = "with" , identifier , "in" , expression , block ;
while-form   = "while" , expression , block ;
times-form   = expression , "times" , block ;

define-stmt  = "define" , identifier , [ "with" , identifier , { "and" , identifier } ] ,
               ":" , block , "end" , [ "function" ] ;

give-stmt    = ( "give" | "return" ) , [ expression ] ;

attempt-stmt = "attempt" , block , "recover" , "as" , identifier , block ,
               "end" , [ "attempt" ] ;

raise-stmt   = "raise" , expression ;
use-stmt     = "use" , identifier , { "," , identifier } ;
break-stmt   = "break" ;
continue-stmt= "continue" ;
stop-stmt    = "stop" ;
expr-stmt    = call-expr ;   (* bare expressions other than calls are errors *)
```

The trailing word after `end` is optional decorative sugar (`end`, `end if`, `end repeat`, `end function`, `end attempt`); when present it **must** match the construct being closed, and a mismatch is an error.

`break` and `continue` are only legal lexically inside a loop; `give` is only legal lexically inside a `define`. Violations are syntax errors.

### 3.3 Expressions and precedence

Expressions are parsed with the following precedence, from loosest to tightest:

| Level | Operators | Associativity |
| --- | --- | --- |
| 1 | `or` | left |
| 2 | `and` | left |
| 3 | `not` (prefix) | — |
| 4 | `==`, `!=`, `<`, `>`, `<=`, `>=`, `is`-forms, `in`, `contains` | left |
| 5 | `+`, `plus`, `-`, `minus` | left |
| 6 | `*`, `times`, `/`, `divided by`, `%`, `mod`, `modulo` | left |
| 7 | unary `-` | prefix |
| 8 | call `f(...)`, index `a[i]`, field `a.b` | postfix |
| 9 | primary | — |

```
expression  = or-expr ;
or-expr     = and-expr , { "or" , and-expr } ;
and-expr    = not-expr , { "and" , not-expr } ;
not-expr    = "not" , not-expr | cmp-expr ;
cmp-expr    = add-expr , { cmp-op , add-expr } ;
add-expr    = mul-expr , { add-op , mul-expr } ;
mul-expr    = unary , { mul-op , unary } ;
unary       = "-" , unary | postfix ;
postfix     = primary , { "(" , [ arg-list ] , ")" | "[" , expression , "]"
                          | "." , identifier } ;
primary     = number | string | boolean | nothing | identifier
             | "(" , expression , ")"
             | "[" , [ arg-list ] , "]"
             | "{" , [ pair , { "," , pair } ] , "}" ;
pair        = ( string | identifier ) , ":" , expression ;
arg-list    = expression , { "," , expression } ;
```

**The `is` tail.** After `is` (and an optional `not`), the parser accepts either a comparison phrase (`greater than`, `less than`, `at least`, `at most`, `equal to`) or a type test. A type test is recognized only when `a`/`an` is followed by a known type word; otherwise `a` is an ordinary variable. Plain `is` means equality.

**Type words:** `number`, `string`, `boolean` (alias `bool`), `list`, `map`, `nothing`, `function`, `module`, `tensor`, `model`.

**The `times` suppression rule.** In the count expression of `repeat N times`, the word `times` does not act as the multiplication operator, so `repeat 12 times` parses correctly. Parenthesized multiplication still works: `repeat (3 times 4) times`.

### 3.4 Map literals

Map keys may be string literals or bare identifiers (reserved words included). The following are equivalent: `{"model": "tiny"}` and `{model: "tiny"}`.

### 3.5 Calls

A call requires parentheses: `f()`, `f(1, 2)`. Statement-position expressions that are not calls are syntax errors with guidance to use `set ... to ...`. `say x` and `write x` are statements, not calls, though `say(x)` also works as a call form.

### 3.6 Built-in statement functions

`say`, `write` and `ask` are built in at the interpreter level: `say` prints values joined by spaces plus a newline; `write` prints without the newline; `ask(prompt)` prints the prompt, flushes output, reads a line from stdin and gives it as a string.

## 4. Values and types

| Type | Description | Truthiness |
| --- | --- | --- |
| `number` | 64-bit float | false iff `0` |
| `string` | Unicode text | false iff empty |
| `boolean` | `true` / `false` | as itself |
| `nothing` | the absence of a value | false |
| `list` | ordered, mutable, shared by reference | false iff empty |
| `map` | insertion-ordered key→value, string keys, shared by reference | false iff empty |
| `function` | user-defined or built-in | true |
| `module` | stdlib namespace | true |
| `tensor` | N-D float array with shape | true |
| `model` | trainable model handle | true |

- **Lists and maps are reference values.** Assigning them to another variable aliases the same storage; `set l[0] to x` is visible through every alias.
- **Ordered maps** preserve insertion order for iteration, `keys`, `values`, JSON serialization and display.
- **Numbers** display without a fractional part when they are whole; division by zero, NaN propagation and infinities are errors or render as `inf`/`NaN`.
- **Deep equality**: `==` compares lists, maps and tensors element-wise; string comparison is by Unicode code points.

## 5. Evaluation semantics

### 5.1 Operators

- `+` on two numbers adds; on a string and any other value, the other value is converted with `display` semantics and concatenated; on two lists it produces a new concatenated list.
- `times` on a string or list and a whole number repeats it (`"ha" times 3`, `[0] times 2`).
- `divided by` raises *division by zero*; `mod` follows the sign of the divisor (Python-style).
- `and`/`or` **short-circuit** and produce booleans.
- `in` tests: substring for string-in-string; deep equality against items for item-in-list; key presence for string-in-map. `contains` swaps the operands.
- Comparisons other than equality require number↔number or string↔string.

### 5.2 Indexing and fields

- Negative indices count from the end (`l[-1]` is the last element); out-of-range indices are errors.
- String indexing yields a one-character string; 1-D tensor indexing yields a number.
- Map lookup with a missing key is an error ("the map has no key ..."); `has` tests presence.
- Dot access on modules resolves functions and constants; on maps it is key access.

### 5.3 Assignment

`set` targets a variable, an index or a field. Inside a function, `set x to ...` creates or updates a **local** variable; mutating a container through an index or field assignment is visible globally (reference semantics).

### 5.4 Control flow

- All four loop forms support `break`, `continue` and nested functions.
- `repeat with i from a to b` is inclusive on both ends; the step defaults to `1` counting up or `-1` counting down, and an explicit `step 0` is an error.
- Iterating a map yields its keys; iterating a string yields one-character strings; iterating a list yields its items (a snapshot).
- `stop` terminates the program immediately from anywhere.

### 5.5 Functions

- Calls are by value for scalars, by reference for lists/maps/tensors/models.
- Argument count must match the parameter count exactly.
- Recursion is limited to depth 100 (§8).
- `give` with no expression returns `nothing`; a function that ends without `give` returns `nothing`.
- Functions see the **globals and their own frame only** — locals of a caller are invisible to the callee.

### 5.6 attempt / recover

A runtime error inside the `attempt` block transfers control to the `recover` block with the error message string bound to the declared name. Errors raised inside `recover` propagate outward. `break`/`continue` from within an `attempt` that sits inside a loop pass through normally.

## 6. Scoping

1. There is one global frame holding builtins, modules and top-level variables.
2. Blocks (`if`, loops, `attempt`) do **not** create scopes.
3. A function call creates one frame; the function sees the globals and its own frame. Assignments inside a function are local; reads fall back to globals.
4. Builtins and modules may be shadowed by user variables; reserved words may not.

## 7. Errors

There are three classes:

- **Syntax errors** — reported by the lexer/parser with a line number and a specific hint (`line 3: expected 'to' in a set statement but found the word 'with'`).
- **Runtime errors** — raised by the interpreter or by `raise`; carry a message and the line of the failing expression/statement. They abort the program unless caught by `attempt`.
- **Module errors** — errors surfaced from stdlib functions with the function name prefixed (`math.sqrt(): cannot take the square root of -1`).

Error text is English, specific, and where possible includes a remedy or a "did you mean" suggestion computed by case-insensitive match.

## 8. Limits

| Limit | Value |
| --- | --- |
| Function recursion depth | 100 |
| Loop iterations | 10,000,000 per loop |
| `range()` output size | 10,000,000 |
| String/list repetition result | 10,000,000 elements |
| JSON nesting depth | 64 |
| `time.sleep` duration | 60,000 ms |

These limits exist to turn hangs and crashes into immediate, explainable errors.
