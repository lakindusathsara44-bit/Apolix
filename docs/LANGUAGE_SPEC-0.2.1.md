# Apolix Language Specification — ALS 0.2.1

**Title:** ALS 0.2.1 — Implementation-Aligned Language Specification (maintenance revision of ALS 0.2; see Appendix C)
**Status:** Draft / 0.x / Not a stable 1.0 release. This document does not freeze the language and does not promise backward compatibility during 0.x.
**Audited baseline:** repository `lakindusathsara44-bit/Apolix`, commit `c1b7367` (merge of PR #23, `feat/language-expansion-foundation`), audited on 2027-01-02.
**Scope:** the language accepted by the `apolix check` and `apolix run` pipeline, and the runtime behavior of the bundled bytecode VM.

This document is the central reference for the language that exists today. Where a companion document (`FORMAL_GRAMMAR.md`, `CORE_LANGUAGE_BASELINE.md`, `TYPE_SYSTEM.md`, `RUNTIME_SEMANTICS.md`, `LEXICAL_SPEC.md`) says something different, the behavior described here was checked against the implementation and its tests, and the difference is listed in [Appendix B](#appendix-b-unresolved-questions-and-documentation-discrepancies).

---

## Contents

0. Normative terms and feature status
1. Introduction
2. Language design principles
3. Source files and program structure
4. Lexical specification
5. Syntax specification
6. Formal grammar
7. Type system
8. Expressions and operators
9. Statements and control flow
10. Functions
11. Text and Unicode semantics
12. Numeric semantics
13. Runtime semantics
14. Memory model and resource management
15. Built-in functions and standard environment
16. Errors and diagnostics
17. Execution and compiler architecture
18. Bytecode and source compatibility
19. Unsupported features
20. Versioning and compatibility
21. Conformance requirements
22. Future language evolution (non-normative)
- Appendix A. Evidence and validation
- Appendix B. Unresolved questions and documentation discrepancies

---

## 0. Normative terms and feature status

### 0.1 Normative keywords

The words **MUST**, **MUST NOT**, **SHOULD**, **SHOULD NOT**, and **MAY** are normative. A statement that uses **MUST** or **MUST NOT** describes behavior that a conformance test can check. Text without these words is descriptive.

- **MUST** / **MUST NOT**: an absolute requirement on a conforming implementation.
- **SHOULD** / **SHOULD NOT**: a strong recommendation; a deviation requires a documented reason.
- **MAY**: an option a conforming implementation is allowed to choose.

Code blocks written as ` ```apxl ` are complete programs that a conforming implementation MUST accept, run, and finish with exit status 0. The expected standard output follows in a ` ```text ` block. Blocks written as ` ```apxl-invalid ` are complete programs that a conforming implementation MUST reject at compile time. Blocks written as ` ```apxl-runtime-error ` are complete programs that MUST compile and then stop with a runtime error of the stated kind. Blocks written as ` ```ebnf ` are grammar.

### 0.2 Feature status labels

| Label | Meaning |
|---|---|
| **Implemented and supported** | Accepted by every pipeline stage that applies and covered by tests or by checked behavior. |
| **Supported but provisional** | Implemented and supported, but may change during 0.x. |
| **Partially implemented** | Some stages accept the feature and others do not, or known gaps exist. Each case is described where it occurs. |
| **Proposed** | Design material only. Not usable in programs. |
| **Explicitly unsupported** | Rejected by the compiler. No syntax or semantics exist for it in ALS 0.2. |

A token that the lexer recognizes is **not** evidence that its feature is supported. A parsed construct is **not** evidence that it is semantically valid. Each feature is classified only after checking all stages.

---

## 1. Introduction

### 1.1 What Apolix is

Apolix is an independent, general-purpose programming language. Its current implementation is a Rust workspace containing a lexer, a parser, a semantic analyzer, a typed intermediate representation (IR), a bytecode lowering and verifier, and a bytecode virtual machine (VM). ALS 0.2 describes the subset of the language that this pipeline accepts today.

The 0.2 subset is deliberately small. It has four value types (`Int`, `Real`, `Text`, `Bool`) and the no-value type `Unit`, mutable and immutable local variables, named functions, `when`/`else`, counted and conditional loops, and one output statement. It has no collections, user-defined types, input, or file or network access.

### 1.2 Purpose

The purpose of this specification is to:

1. define the language that the current compiler and VM accept, precisely enough that a second team could write a conforming front end or back end;
2. separate what is implemented from what is planned; and
3. serve as the baseline for future changes, which must update this document.

### 1.3 Design philosophy

Apolix aims to be simple but powerful, beginner-friendly without hiding advanced capability, and distinctive in its syntax. Its static type checking, predictable runtime errors, and source-located diagnostics follow from these aims. The full set of guiding principles is in [Section 2](#2-language-design-principles).

### 1.4 Intended programming domains

The project intends Apolix for general-purpose programs, scripts, and teaching. These are **design intents**, not current capabilities. In ALS 0.2 the only practical use is writing small programs that compute values and print them. Nothing in 0.2 supports file access, networking, input, concurrency, or web development.

### 1.5 Execution model

A source file passes through the pipeline below. Each stage MUST produce the same observable behavior for a given source file as defined in this specification.

```text
.apxl source
  → lexer → core parser → semantic analysis → typed IR
  → bytecode lowering → bytecode verification → VM execution
```

The reference implementation executes the verified bytecode in memory. The CLI does not write bytecode files. A future native backend is planned and MUST preserve the VM's observable behavior (see [Section 17](#17-execution-and-compiler-architecture)).

### 1.6 File formats

- **Source files** use the extension `.apxl`. They are UTF-8 text ([Section 3](#3-source-files-and-program-structure)).
- **Bytecode files** use the extension `.apxb`. They are a binary container with a versioned header. In the current repository this format is available only through library functions of the `apolix-bytecode` crate. The `apolix` CLI does not read or write `.apxb`. Its format is defined by `docs/BYTECODE_SPEC.md` and summarized in [Section 18](#18-bytecode-and-source-compatibility).

### 1.7 Full Syntax and Dot Syntax

Apolix has two source spellings:

- **Full Syntax** — a program wrapped in `apolix "Name" { … }`, with functions and exactly one `main` block.
- **Dot Syntax** — a compact script in which a leading `.` command selects an implicit `main` block. A Dot program cannot contain functions or the `apolix` wrapper.

Both spellings produce the same core AST (`CoreProgram`), go through the same semantic analyzer, and are lowered by the same IR and bytecode stages. They are two spellings of one language. Dot Syntax MUST NOT introduce different type rules or runtime behavior. The Dot command statements are also accepted inside Full Syntax blocks by the current parser; this was an open question (item U-1 in [Appendix B](#appendix-b-unresolved-questions-and-documentation-discrepancies)), resolved in ALS 0.2.1 by documenting it in the grammar.

### 1.8 Implementation status

At this baseline the following hold, as verified in the audit (see [Appendix A](#appendix-a-evidence-and-validation)):

- The lexer, core parser, semantic analyzer, IR lowering, bytecode lowering and verifier, and VM are implemented for the subset described here.
- The `apolix` CLI supports `apolix check <file.apxl>` and `apolix run <file.apxl>`.
- The repository's test suite passes (107 tests across the workspace).
- The memory-management crates (`apolix-memory`, `apolix-runtime`, `apolix-types`) contain no implementation. A garbage collector, resource cleanup, and a native backend do not exist.

### 1.9 Independence from the implementation

The language is defined by this document. Rust types, crate boundaries, error message wording, and the VM's internal representation are **not** language rules. Where this document says a value is a 64-bit signed integer or an IEEE-754 binary64 number, that is the language definition, and the Rust types the reference implementation uses to provide it are an implementation choice.

---

## 2. Language design principles

These principles guide language decisions. Each is stated in engineering terms and with its current status.

1. **Simplicity.** A feature MUST NOT be added unless it solves a problem that the smaller language cannot solve acceptably. Status: applied to the 0.2 subset, which omits many constructs on purpose.
2. **Readability.** Code SHOULD state its intent without hidden conventions. Status: keywords are words (`when`, `loop … times`, `let`/`var`); operators follow conventional mathematical meaning.
3. **Learnability.** A beginner SHOULD be able to write a working program with few concepts. Status: Dot Syntax provides a single-line output form (`.l "Hello"`) that needs no wrapper.
4. **Consistency.** A construct SHOULD behave the same way wherever it appears. Status: partially met. Dot commands and Full statements share semantics, but the parser also accepts Dot commands inside Full blocks, which the grammar does not list (see U-1).
5. **Static safety.** Type errors, undefined names, and illegal mutation SHOULD be reported before execution. Status: implemented for the 0.2 types, with the gaps listed in [Section 16](#16-errors-and-diagnostics) and [Appendix B](#appendix-b-unresolved-questions-and-documentation-discrepancies).
6. **Predictability.** Every operation MUST have a defined result or a defined error. Status: implemented. Integer overflow, division by zero, and non-finite real results are defined runtime errors. No operation has undefined behavior in the language.
7. **Performance.** The language MAY be implemented with any strategy that preserves observable behavior. No performance guarantee is made in ALS 0.2.
8. **Extensibility.** Reserved words and proposed syntax SHOULD leave room for future features without breaking existing programs. Status: the lexer reserves many words that have no meaning yet (see [Section 4.5](#45-reserved-words)). Giving a reserved word a meaning is a language change and MUST be documented.
9. **Cross-platform compatibility.** Program meaning MUST NOT depend on the host operating system or processor. Status: the language definition is platform-neutral. This audit ran the reference implementation on Linux only.
10. **Backward compatibility.** Changes to supported syntax or semantics MUST be documented. Status: no compatibility guarantee exists during 0.x (see [Section 20](#20-versioning-and-compatibility)).

---

## 3. Source files and program structure

### 3.1 Source files

- A source file MUST be UTF-8 encoded. Invalid UTF-8 is not a valid source file.
- The file extension SHOULD be `.apxl`. The CLI accepts any path and does not check the extension.
- A byte order mark (U+FEFF) at the start of the file is **rejected** with a lexical error. *(Observed; not covered by repository tests.)*
- Line endings MAY be LF or CR LF. A carriage return outside a string literal is ignored ([Section 4.2](#42-whitespace-and-newlines)).

### 3.2 Entry point

Execution begins at the `main` block. The `main` block runs once, from its first statement to its last, or stops early at a runtime error. Functions run only when called. Execution ends when `main` completes, and the process exits with status 0 (see [Section 13](#13-runtime-semantics)).

### 3.3 Full Syntax program structure

A Full Syntax program has this shape:

```apxl
apolix "FirstProgram" {
    fn add(left: Int, right: Int) -> Int {
        return left + right
    }

    main {
        let name: Text := "Apolix"
        var total: Int := add(12, 8)
        total <- total + 1
        out("Hello, " + name)
        out(total)
    }
}
```

```text
Hello, Apolix
21
```

Rules:

- The program MUST begin with the keyword `apolix`, followed by a quoted program name, followed by `{`.
- The body MUST contain zero or more function declarations and exactly one `main` block, in any order.
- The body MUST end with `}`. Only whitespace and comments may follow it.

### 3.4 Dot Syntax program structure

A file is a Dot program when its first token, after any leading line feeds and semicolons, is `.`. Comments are removed before this check, so a comment before the first `.` is allowed.

```apxl
.l "Hello World"

.v age = 21

.c age >= 18 {
    .l "Adult"
}
.e {
    .l "Minor"
}
```

```text
Hello World
Adult
```

A Dot program:

- behaves as if its statements were the body of a `main` block;
- has the implicit program name `DotProgram`, which has no runtime effect;
- MUST NOT contain `apolix` wrappers or function declarations. A function declaration in a Dot program is a syntax error.

### 3.5 Function declaration placement

A function declaration MUST appear at the top level of a Full Syntax program, between the program braces. Functions MUST NOT be nested inside other functions or blocks. A function MAY appear before or after `main`.

### 3.6 Program name

The name is a string literal. Its content is arbitrary apart from the rules for string literals ([Section 4.7](#47-literals)), and an empty name is accepted. The name has no effect on execution or on output. It is stored in the bytecode program's name field only.

### 3.7 Main block requirements

- A Full Syntax program MUST contain exactly one `main` block. A missing or duplicate `main` is a syntax error.
- The keyword `main` MUST be followed by `{` on the same line. A line feed between `main` and `{` is a syntax error. *(This differs from `fn` declarations, which allow line feeds before the body; see U-4.)*
- An empty `main` block is valid and produces no output.

```apxl
apolix "Empty" {
    main { }
}
```

```apxl-invalid
# Error: expected '{' to start main block
apolix "Bad" {
    main
    { out(1) }
}
```

### 3.8 Statement termination

Simple statements (declarations, assignments, `out`, `return`, calls, and Dot `.l`, `.v`) end at one of:

- a semicolon `;`,
- a line feed,
- a closing `}` of the enclosing block, which is not consumed, or
- the end of the file.

Consecutive semicolons and line feeds are allowed between statements. Two simple statements on one line MUST be separated by a semicolon. Compound statements (`when`, `loop`, `while`, and Dot `.c`, `.r`, `.w`) own their blocks and need no terminator.

```apxl
apolix "Terminators" {
    main {
        let x := 1; let y := 2;
        out(x + y)
    }
}
```

```text
3
```

```apxl-invalid
# Error: expected ';' or a line break after statement
apolix "Bad" { main { out(1) out(2) } }
```

---

## 4. Lexical specification

The lexer converts UTF-8 text into a sequence of tokens. Lexical analysis collects all lexical errors in the file before parsing is attempted.

### 4.1 Character set and encoding

- Source text is a sequence of Unicode scalar values encoded as UTF-8.
- Identifiers use ASCII letters, ASCII digits, and the underscore only ([Section 4.4](#44-identifiers)).
- String literals may contain any Unicode scalar value except the double quote, the backslash, and the line feed, written directly or by escape (see [Section 4.7](#47-literals)).
- Any other character outside a string or comment is an invalid token ([Section 4.9](#49-invalid-tokens-and-lexical-errors)).

### 4.2 Whitespace and newlines

- Space (U+0020), horizontal tab (U+0009), and carriage return (U+000D) are whitespace. They separate tokens and are otherwise ignored. Inside a string literal a carriage return is kept as an ordinary character.
- A line feed (U+000A) is a token, `NL`. It terminates simple statements ([Section 3.8](#38-statement-termination)) and has no other effect. Line feeds inside expressions and argument lists are **not** ignored: a line feed where an operand or `)` is expected is a syntax error.

### 4.3 Comments

- A `#` outside a string starts a line comment. The comment runs up to, but not including, the next line feed.
- Block comments do not exist. `/* … */` is a syntax error.
- A `#` inside a string literal is ordinary text.

### 4.4 Identifiers

```ebnf
identifier_start = letter | "_" ;
identifier_part  = letter | digit | "_" ;
identifier       = identifier_start , { identifier_part } ;
letter           = "A" … "Z" | "a" … "z" ;
digit            = "0" … "9" ;
```

- Identifiers are **ASCII only**. A non-ASCII letter such as `é` is an invalid character.
- Identifiers are **case-sensitive**: `Total`, `total`, and `TOTAL` are different names.
- An identifier MUST NOT be a reserved word ([Section 4.5](#45-reserved-words)).
- Variable names and function names occupy separate namespaces. A variable MAY have the same name as a function, and `f` refers to the variable while `f(…)` calls the function. *(Observed; not covered by repository tests.)*
- The function name `to_text` is reserved for the built-in conversion function. A program cannot declare a function with that name ([Section 15](#15-built-in-functions-and-standard-environment)). A variable MAY be named `to_text`. *(Observed.)*

### 4.5 Reserved words

The lexer treats every word below as a keyword. A keyword cannot be used as an identifier, so `let to := 1` is a syntax error. Keywords are case-sensitive.

| Status | Reserved words |
|---|---|
| **Used by ALS 0.2** | `apolix`, `main`, `fn`, `let`, `var`, `return`, `out`, `when`, `else`, `loop`, `times`, `while`, `and`, `or`, `not`, `true`, `false`, `Text`, `Int`, `Real`, `Bool`, `Unit` |
| **Lowercase type aliases, accepted as type names** | `text` (= `Text`), `unit` (= `Unit`), `byte` (= `Byte`; rejected by analysis, see [Section 7.1](#71-core-types)) |
| **Lowercase type words, reserved but rejected as types** | `integer`, `decimal`, `boolean` |
| **Reserved type word for an unsupported type** | `Byte` (accepted by the parser, rejected by analysis) |
| **Reserved for proposed or unimplemented syntax** | `project`, `begin`, `finish`, `define`, `change`, `as`, `to`, `constant`, `produces`, `give`, `display`, `then`, `otherwise`, `endwhen`, `repeat`, `endrepeat`, `do`, `endwhile`, `function`, `endfunction`, `structure`, `field`, `endstructure`, `class`, `endclass`, `attempt`, `recover`, `error`, `endattempt`, `allow`, `verify`, `require`, `null` |

Dot command letters (`l`, `v`, `c`, `e`, `r`, `w`) are **not** keywords. They are ordinary identifier tokens that the parser interprets only after a `.`, so they remain usable as variable and function names.

Reserving a word does not give it meaning. Using a reserved-but-unused word in a program is a syntax error.

### 4.6 Operators and punctuation

| Token | Spelling | Meaning in ALS 0.2 |
|---|---|---|
| `+` `-` `*` `/` `%` | arithmetic | binary operators; `+` and `-` are also unary |
| `==` `!=` | equality | binary |
| `<` `<=` `>` `>=` | ordering | binary |
| `!` | logical not | unary (same as `not`) |
| `=` | single equals | only in Dot `.v name = expr` |
| `:=` | initialize | separates a declaration's type and initial value |
| `<-` | update | assignment `name <- expr` |
| `->` | arrow | separates a parameter list from its return type |
| `( ) { } , : . ;` | punctuation | grouping, blocks, separators, types, Dot commands |
| `[ ]` | brackets | **tokenized but has no grammar**; any use is a syntax error |

Any other operator character is an invalid token. For example, `&`, `|`, `^`, `?`, `@`, and `+=` are invalid or undefined in ALS 0.2 (see [Section 19](#19-unsupported-features)).

**Token-boundary hazard.** The lexer reads `<-` as a single token whenever the characters are adjacent, with or without spaces. Therefore `a<-1` is an assignment of `1` to `a`, not a comparison with `-1`. To compare with a negative literal, write a space: `a < -1`. *(Observed.)*

### 4.7 Literals

#### 4.7.1 Integer literals

```ebnf
integer = digit , { [ "_" ] , digit } ;
```

- Digits MAY be separated by single underscores placed between two digits.
- Leading zeros are allowed. `007` has the value 7.
- The value MUST be representable as a signed 64-bit integer (0 to 9223372036854775807). A larger literal is a compile-time error from IR lowering. Because a minus sign is an operator, the most negative `Int` value cannot be written as a literal; it must be computed, for example `-9223372036854775807 - 1`.
- Hexadecimal, binary, octal, and exponent forms are not supported ([Section 19](#19-unsupported-features)).

#### 4.7.2 Real literals

```ebnf
real = integer , "." , digit , { [ "_" ] , digit } ;
```

- A real literal MUST have digits on both sides of the decimal point. `1.` and `.5` are not real literals.
- The value is the binary64 number nearest to the decimal text.
- A real literal whose value is not finite in binary64 (for example, too many digits) is a **compile-time** error (ALS 0.2.1). `apolix check` and `apolix run` both report it.
- Exponent notation is not supported.

#### 4.7.3 String literals

```ebnf
string        = '"' , { string_char | escape } , '"' ;
string_char   = ? any Unicode scalar value except '"', '\', and LF ? ;
escape        = "\" , ( '"' | "\" | "n" | "r" | "t" | "0" ) ;
```

- A string literal MUST be closed on the same line. A raw line feed inside it is a lexical error.
- A raw carriage return inside a string is kept as a character. *(Observed.)*
- A string literal MAY contain any other Unicode scalar value, including the NUL character (written `\0` or directly). *(Observed: `\0` outputs a NUL byte.)*

#### 4.7.4 Boolean literals

`true` and `false` are `Bool` literals.

### 4.8 Escape sequences

| Escape | Character |
|---|---|
| `\"` | double quote (U+0022) |
| `\\` | backslash (U+005C) |
| `\n` | line feed (U+000A) |
| `\r` | carriage return (U+000D) |
| `\t` | horizontal tab (U+0009) |
| `\0` | NUL (U+0000) |

Any other backslash sequence is a lexical error: `unsupported escape sequence`.

### 4.9 Invalid tokens and lexical errors

The following are lexical errors. Each is reported with a source position, and all lexical errors in a file are reported together.

- A character that does not begin any token, for example `@`, `?`, `&`, `|`, `^`, `'`, or a non-ASCII letter outside a string or comment.
- A numeric separator that is not between two digits, for example `1_` or `1__0`.
- An unterminated string, a raw line feed inside a string, or an unterminated escape.
- An unsupported escape sequence.
- A byte order mark at the start of the file.

### 4.10 Lexical examples

```apxl
apolix "Lex" {
    main {
        # A comment. The next line uses underscores in an integer and a real.
        out(1_000 + 2)      # 1002
        out(1_000.5)        # 1000.5
        out("tab:\t|")
    }
}
```

```text
1002
1000.5
tab:	|
```

---

## 5. Syntax specification

### 5.1 Full Syntax statements

The following statements are valid inside any block (`main`, function bodies, and nested `when`, `loop`, and `while` bodies).

| Statement | Form | Meaning |
|---|---|---|
| Immutable declaration | `let name [: Type] := expr` | Declares an immutable local. |
| Mutable declaration | `var name [: Type] := expr` | Declares a mutable local. |
| Assignment | `name <- expr` | Assigns to a mutable local. |
| Output | `out(expr)` | Writes the value and a newline to standard output. |
| Return | `return [expr]` | Leaves a function, with or without a value. |
| Call statement | `f(args)` | Calls a function and discards any result. |
| Conditional | `when cond { … } [else { … }]` | Runs one branch. |
| Counted loop | `loop count times { … }` | Runs a body `count` times. |
| While loop | `while cond { … }` | Runs a body while the condition holds. |

A declaration always has an initializer. The type annotation is optional. Without it, the type is taken from the initializer.

### 5.2 Full Syntax example

```apxl
apolix "Control" {
    fn classify(score: Int) -> Text {
        when score >= 90 {
            return "A"
        } else {
            when score >= 50 {
                return "pass"
            } else {
                return "fail"
            }
        }
    }

    main {
        var total: Int := 0
        loop 3 times {
            total <- total + 40
        }
        out(total)
        out(classify(total))

        var i: Int := 0
        while i < 2 {
            out(to_text(i))
            i <- i + 1
        }
    }
}
```

```text
120
A
0
1
```

### 5.3 Dot Syntax commands

| Command | Form | Equivalent Full statement |
|---|---|---|
| `.l` | `.l expr` | `out(expr)` |
| `.v` | `.v name = expr` | `var name := expr` (type inferred) |
| `.c` | `.c cond { … }` | `when cond { … }` |
| `.e` | `.e { … }` after `.c` | `else { … }` |
| `.w` | `.w cond { … }` | `while cond { … }` |
| `.r` | `.r count { … }` | `loop count times { … }` |

`.e` MUST immediately follow a `.c` block, and a line feed or semicolon may appear between them. `.e` is not a statement by itself. `.l` and `.v` are simple statements and follow the termination rules in [Section 3.8](#38-statement-termination). Dot commands do not accept type annotations: `.v x: Int = 1` is a syntax error.

To change an existing variable inside a Dot loop, use assignment, not `.v`:

```apxl
.v total = 0
.r 3 {
    total <- total + 1
}
.l total
```

```text
3
```

A `.v` declaration inside a loop body creates a new variable in that body's scope and does not change the outer one.

Dot Syntax cannot declare functions, and it has no `apolix` wrapper.

### 5.4 Expressions

Expressions are built from literals, variable names, parenthesized expressions, function calls, unary operators, and binary operators. The full precedence and associativity rules are in [Section 8](#8-expressions-and-operators).

---

## 6. Formal grammar

This grammar describes the structure the parser accepts. Static validity (types, names, returns) is defined in later sections. Terminals are written in double quotes. `NL` is a line-feed token. `EOF` is end of input. Comments and whitespace are removed by the lexer and do not appear in this grammar.

### 6.1 Program

```ebnf
source          = separators , ( dot_program | full_program ) ;

dot_program     = &"." , { statement , separators } , EOF ;
                  (* "&" is a lookahead: the first token must be "." *)

full_program    = "apolix" , string , separators , "{" , separators ,
                  { top_level , separators } , "}" , separators , EOF ;

top_level       = function_decl | main_block ;
main_block      = "main" , block ;
                  (* "{" must be on the same line as "main" *)

function_decl   = "fn" , identifier , "(" , [ parameter , { "," , parameter } ] , ")" ,
                  "->" , type_name , separators , block ;
parameter       = identifier , ":" , type_name ;

separators      = { NL | ";" } ;
```

### 6.2 Blocks and statements

```ebnf
block           = "{" , separators , { statement , separators } , "}" ;

statement       = declaration | assignment | output | return_stmt | call_stmt
                | when_stmt | loop_stmt | while_stmt | dot_statement ;

declaration     = ( "let" | "var" ) , identifier , [ ":" , type_name ] ,
                  ":=" , expression , statement_end ;
assignment      = identifier , "<-" , expression , statement_end ;
output          = "out" , "(" , expression , ")" , statement_end ;
return_stmt     = "return" , [ expression ] , statement_end ;
call_stmt       = identifier , call_suffix , { call_suffix } , statement_end ;
                  (* the whole statement must be a call; a call followed by an
                     operator, such as f(1) + 2, is a syntax error *)
call_suffix     = "(" , [ argument_list ] , ")" ;

when_stmt       = "when" , expression , separators , block ,
                  [ separators , "else" , separators , block ] ;
loop_stmt       = "loop" , expression , "times" , separators , block ;
while_stmt      = "while" , expression , separators , block ;

statement_end   = ";" , { NL }
                | NL
                | lookahead( "}" | EOF ) ;
```

The `return` expression is omitted when the next token is `;`, `NL`, `}`, or `EOF`.

### 6.3 Dot statements

```ebnf
dot_statement   = dot_output | dot_variable | dot_conditional | dot_repeat | dot_while ;

dot_output      = "." , "l" , expression , statement_end ;
dot_variable    = "." , "v" , identifier , "=" , expression , statement_end ;
dot_conditional = "." , "c" , expression , separators , block ,
                  [ separators , "." , "e" , separators , block ] ;
dot_repeat      = "." , "r" , expression , separators , block ;
dot_while       = "." , "w" , expression , separators , block ;
```

`l`, `v`, `c`, `e`, `r`, and `w` are identifier tokens following `.`, not keywords. A `.` followed by any other name is a syntax error. Note that `dot_statement` is accepted inside `block`, which means Dot commands are also allowed in Full Syntax blocks. The reference grammar in `FORMAL_GRAMMAR.md` does not list this (see U-1).

### 6.4 Types and expressions

```ebnf
type_name       = "Text" | "text" | "Int" | "Real" | "Bool" | "Unit" | "unit"
                | "Byte" | "byte" | identifier ;
                  (* only Text, Int, Real, Bool, and Unit are usable; see 7.1 *)

expression      = or_expr ;
or_expr         = and_expr , { "or" , and_expr } ;
and_expr        = equality_expr , { "and" , equality_expr } ;
equality_expr   = relational_expr , { ( "==" | "!=" ) , relational_expr } ;
relational_expr = additive_expr , { ( "<" | "<=" | ">" | ">=" ) , additive_expr } ;
additive_expr   = multiplicative_expr , { ( "+" | "-" ) , multiplicative_expr } ;
multiplicative_expr = unary_expr , { ( "*" | "/" | "%" ) , unary_expr } ;
unary_expr      = ( "+" | "-" | "not" | "!" ) , unary_expr
                | call_expression ;
call_expression = primary , { "(" , [ argument_list ] , ")" } ;
argument_list   = expression , { "," , expression } ;
primary         = integer | real | string | "true" | "false" | identifier
                | "(" , expression , ")" ;

integer         = digit , { [ "_" ] , digit } ;
real            = integer , "." , digit , { [ "_" ] , digit } ;
string          = '"' , { string_char | escape } , '"' ;
```

### 6.5 Precedence and associativity

| Level | Operators | Associativity |
|---:|---|---|
| 1 (lowest) | `or` | left |
| 2 | `and` | left |
| 3 | `==` `!=` | left |
| 4 | `<` `<=` `>` `>=` | left |
| 5 | `+` `-` (binary) | left |
| 6 | `*` `/` `%` | left |
| 7 | `+` `-` `not` `!` (unary) | right (prefix) |
| 8 (highest) | call `f(…)`, parentheses | left (postfix) |

Parentheses override precedence. Unary operators bind more tightly than `*`, so `-a * b` means `(-a) * b`. `not` also binds tightly: `not a == b` means `(not a) == b`.

### 6.6 Positive and negative examples

```apxl
apolix "Precedence" {
    main {
        out(2 + 3 * 4)          # 14
        out(10 - 4 - 3)         # 3
        out(-2 * 3)             # -6
        out(not true == false)  # true
    }
}
```

```text
14
3
-6
true
```

Invalid syntax:

```apxl-invalid
# Error: expected expression (a newline is not an operand)
apolix "Bad" { main { out(1 +
    2) } }
```

```apxl-invalid
# Error: expected '<-' for assignment or a function call
apolix "Bad" { main { var x: Int := 1; x } }
```

```apxl-invalid
# Error: expected a supported statement (function declarations must be top-level)
apolix "Bad" { fn outer() -> Int { fn inner() -> Int { return 1 } return 2 } main { } }
```

```apxl-invalid
# Error: expected an expression (arrays are not supported)
apolix "Bad" { main { let a := [1, 2] } }
```

---

## 7. Type system

### 7.1 Core types

| Type | Spelling(s) | Status | Representation in ALS 0.2 |
|---|---|---|---|
| `Int` | `Int` | Implemented and supported | Signed 64-bit integer. |
| `Real` | `Real` | Implemented and supported | IEEE-754 binary64 number. |
| `Text` | `Text`, `text` | Implemented and supported | UTF-8 text sequence. |
| `Bool` | `Bool` | Implemented and supported | Boolean, `true` or `false`. |
| `Unit` | `Unit`, `unit` | Partially implemented | Return type only. Cannot be a parameter or variable type (ALS 0.2.1). See 7.4. |
| `Byte` | `Byte`, `byte` | Explicitly unsupported | Reserved. Rejected by analysis. |
| Named types | any other identifier | Explicitly unsupported | Rejected by analysis: "user-defined types are not available yet". |

Only these spellings are core types: `Int`, `Real`, `Text`, `Bool`, `Unit`, and the lowercase aliases `text` and `unit`. The lowercase words `integer`, `decimal`, and `boolean` are reserved, and the parser rejects them as type names. A lowercase `int` is not reserved, so it is an identifier and is rejected as an unknown named type.

### 7.2 Static checking

A program is statically checked before it runs. The analyzer MUST reject:

- a reference to an undefined variable or function;
- an assignment to an immutable variable or parameter;
- a redeclaration in the same scope;
- an initializer, assignment, argument, or return value whose type does not match the expected type;
- a condition that is not `Bool`;
- a repeat count that is not `Int`;
- an operator applied to operands of unsupported types;
- a call with the wrong number of arguments;
- a non-`Unit` function that may finish without returning a value (structural rule in 10.4);
- a `return` outside a function, and a `return` without a value in a non-`Unit` function.

### 7.3 Type inference

Inference applies only to declarations that have no type annotation. Such a declaration takes the exact type of its initializer.

- `let x := 1` gives `x` type `Int`.
- `var y := 1.5` gives `y` type `Real`.
- A declaration with both an annotation and an initializer MUST have an initializer whose type equals the annotation.

There is no inference for function parameters, return types, or literals without context. Inference is not global or bidirectional.

```apxl
apolix "Inference" {
    main {
        let count := 3
        var ratio := 0.5
        var label: Text := "x"
        ratio <- ratio * 2.0
        out(count)
        out(ratio)
        out(label)
    }
}
```

```text
3
1.0
x
```

### 7.4 The `Unit` type

`Unit` is a function return type meaning "no value". The analyzer accepts `Unit` in more places than the rest of the pipeline can use:

- A function MAY declare `-> Unit`. A bare `return` is its only legal return form.
- A `Unit` call MAY be used as a statement. Its result is discarded.
- A `Unit` call used as a value is a compile-time error, reported by the analyzer (ALS 0.2.1; earlier versions reported it only during IR lowering): `a Unit-returning call cannot be used where a value is required`.
- `out(f())` with a `Unit` call is a semantic error: `cannot display a Unit value`.
- A parameter or variable MUST NOT have type `Unit` (ALS 0.2.1). Such a declaration is a compile-time error, for example `parameter 'x' cannot have type Unit`.

The native backend conformance contract states that `Unit` "is not a storable first-class value". ALS 0.2.1 enforces this for parameters and variables (see U-6, resolved).

### 7.5 Type compatibility

Two types are compatible only when they are identical. There is **no implicit conversion** between `Int` and `Real` at bindings, assignments, arguments, or returns. The only implicit numeric conversion is the promotion described in [Section 8.6](#86-numeric-promotion), which applies to arithmetic operators only.

```apxl-invalid
# Error: initializer has type Int; expected Real
apolix "Bad" { main { let x: Real := 1 } }
```

```apxl-invalid
# Error: function argument has type Int; expected Real
apolix "Bad" {
    fn half(x: Real) -> Real { return x / 2.0 }
    main { out(half(1)) }
}
```

### 7.6 Mutable and immutable variables

| Binding | Mutable | Reassignable with `<-` |
|---|---|---|
| `let name := …` | no | no |
| `var name := …` | yes | yes |
| `.v name = …` | yes | yes |
| function parameter | no | no |

### 7.7 Scope rules

- **Main scope.** Variables declared directly in `main` live in the main scope. Variables declared in `main` are visible for the rest of `main`.
- **Function scope.** Each function has its own scope containing its parameters and the top-level statements of its body. A function cannot see `main`'s variables or any other function's locals. Functions are not closures.
- **Block scope.** The bodies of `when`, `else`, `loop`, and `while` each create a new nested scope. Variables declared in such a body are not visible after the body ends.
- **Duplicates.** Declaring a name twice in the same scope is an error. A function's parameter names and its body's top-level declarations share one scope, so `fn f(x: Int) -> Int { let x := 2 … }` is an error. *(Observed.)*
- **Shadowing.** A declaration in a nested scope MAY shadow a name from an outer scope, including with a different type. The shadowing declaration is the only visible binding until its scope ends.

```apxl
apolix "Shadow" {
    main {
        var item: Int := 1
        when true {
            let item: Text := "inner"
            out(item)
        }
        out(item)
    }
}
```

```text
inner
1
```

### 7.8 Invalid type operations

The following are type errors. Each rule corresponds to a diagnostic in [Section 16](#16-errors-and-diagnostics).

| Operation | Allowed operand types | Result |
|---|---|---|
| `+` | `Int`+`Int`, numeric mixes, `Text`+`Text` | `Int`, `Real`, or `Text` |
| `-` `*` `/` `%` | `Int` and `Real` | `Int`, or `Real` if either operand is `Real` |
| unary `+` `-` | `Int`, `Real` | same type |
| `and` `or` | `Bool`, `Bool` | `Bool` |
| `not` `!` | `Bool` | `Bool` |
| `==` `!=` | identical types | `Bool` |
| `<` `<=` `>` `>=` | identical `Int`, identical `Real`, or identical `Text` | `Bool` |
| `when`, `while` condition | `Bool` | — |
| `loop` count | `Int` | — |

Invalid examples: `"a" - "b"`, `not 1`, `+"a"`, `true < false`, `1 == 1.0`, and `1 + "x"` are all type errors.

### 7.9 Known gaps

- There is no explicit conversion function between numeric types.
- Equality between `Int` and `Real` is rejected, even though arithmetic between them is allowed. *(Observed.)*
- `Unit` values cannot be produced, stored, or passed. ALS 0.2.1 rejects `Unit` as a parameter or variable type.
- There are no user-defined, generic, optional, or collection types (see [Section 19](#19-unsupported-features)).

---

## 8. Expressions and operators

### 8.1 Operator categories

- **Arithmetic:** `+`, `-`, `*`, `/`, `%`, and unary `+`, `-`.
- **Comparison (ordering):** `<`, `<=`, `>`, `>=`.
- **Equality:** `==`, `!=`.
- **Logical:** `and`, `or`, `not`, `!`.
- **Text concatenation:** `+` on two `Text` operands.
- **Grouping and calls:** `( … )`, `name(args)`.

### 8.2 Precedence and associativity

The precedence table is in [Section 6.5](#65-precedence-and-associativity). Every binary operator is left-associative. For example, `10 - 4 - 3` is `(10 - 4) - 3`, which is `3`, and `100 / 10 / 5` is `2`.

### 8.3 Function calls

A call has the form `callee(arguments)`. In ALS 0.2 the callee MUST be a simple function name. The following are syntax-accepted but rejected by analysis: calls on parenthesized expressions, chained calls such as `f(1)(2)`, and calls on literals.

Arguments are evaluated from left to right, then the call is made. The number of arguments MUST equal the number of parameters, and each argument's type MUST equal its parameter's type.

### 8.4 Evaluation order

Operands and arguments are evaluated from left to right. The reference VM evaluates both operands of every binary operator, including `and` and `or`, before applying the operator. *(Observed: `out(f("left") + g("right"))` prints `left`, then `right`.)*

### 8.5 `and` and `or` are not short-circuiting

Both operands of `and` and `or` are always evaluated. The right operand's side effects (including output and runtime errors) happen even when the left operand already decides the result.

```apxl
apolix "Eager" {
    fn note(tag: Text) -> Bool {
        out(tag)
        return true
    }
    main {
        out(false and note("right ran"))
    }
}
```

```text
right ran
false
```

Short-circuit evaluation is a proposed semantic change (see [Section 22](#22-future-language-evolution-non-normative)). Programs MUST NOT rely on `and` or `or` to skip evaluation. The choice between eager and short-circuit evaluation is an open design decision (Appendix C).

### 8.6 Numeric promotion

- When an `Int` operand and a `Real` operand meet in `+`, `-`, `*`, `/`, or `%`, the `Int` operand is converted to `Real` and the result is `Real`.
- When both operands are `Int`, the result is `Int`.
- Promotion applies **only** to these arithmetic operators. Equality, ordering, bindings, assignments, arguments, and returns do not promote. `1 == 1.0` and `1 < 2.0` are type errors.

```apxl
apolix "Promote" {
    main {
        out(1 + 2.0)
        out(7 / 2)
        out(7.0 / 2)
    }
}
```

```text
3.0
3
3.5
```

### 8.7 Logical operators

`and`, `or`, `not`, and `!` require `Bool` operands. `!` and `not` are the same operator. Both `!` and `not` bind as unary operators; `!=` is the inequality operator and is a separate token.

### 8.8 Text concatenation

`+` on two `Text` values returns a new `Text` containing the left value followed by the right value. `+` between `Text` and any other type is a type error. No implicit conversion to `Text` exists; use `to_text` ([Section 15](#15-built-in-functions-and-standard-environment)).

```apxl
apolix "Concat" {
    main {
        let name: Text := "Apolix"
        out("Hello, " + name + "!")
        out("n=" + to_text(3))
    }
}
```

```text
Hello, Apolix!
n=3
```

### 8.9 Equality and ordering

- `==` and `!=` require identical operand types. They are defined for `Int`, `Real`, `Text`, and `Bool`.
- `Real` equality follows IEEE-754 (`-0.0 == 0.0` is `true`). NaN cannot occur as a value ([Section 12.4](#124-non-finite-values)).
- `Text` equality compares the complete sequence of Unicode scalar values.
- Ordering is defined for `Int`, `Real`, and `Text`. `Text` ordering is by Unicode code point ([Section 11.4](#114-text-comparison)). Ordering on `Bool` is a type error.

### 8.10 Operator semantic errors

```apxl-invalid
# Error: arithmetic operators require numeric operands
apolix "Bad" { main { out("a" - "b") } }
```

```apxl-invalid
# Error: 'not' requires a Bool operand
apolix "Bad" { main { out(not 1) } }
```

---

## 9. Statements and control flow

### 9.1 Variable declarations

`let` and `var` create a binding in the current scope. The initializer is evaluated before the new name is bound. Inside its own initializer a name refers to an outer binding of the same name if one exists. Otherwise the reference is an error. `let x := x` with no outer `x` is an undefined-variable error (followed by a second, redundant "cannot infer the type" diagnostic). With an outer `x`, `let x := x + 1` uses the outer value. *(Observed.)*

### 9.2 Assignment

`name <- expr` evaluates `expr`, then stores the value in the mutable variable `name`. The assignment target MUST be a simple name. `name` MUST be mutable and in scope, and the value's type MUST equal the variable's type.

### 9.3 Output

`out(expr)` evaluates `expr`, writes its text form to standard output, and writes a line feed. The argument MUST be a single expression that is not `Unit`. `out` is a statement, not a function, and it has no value, so it cannot be used inside another expression.

### 9.4 Conditional execution

`when cond { A } else { B }` evaluates `cond` once, then executes `A` if it is `true` or `B` if it is `false`. The `else` branch is optional. Each branch has its own scope. `else when …` is not supported; an `else` MUST be followed by a block.

### 9.5 Counted loops

`loop count times { body }` MUST evaluate `count` exactly once, before the first iteration. The count MUST be `Int`. The body then runs that many times. A count less than or equal to zero runs the body zero times. Changing a variable used in the count expression does not change the number of iterations.

```apxl
apolix "Count" {
    main {
        var n: Int := 3
        loop n times {
            n <- n + 1
            out(n)
        }
    }
}
```

```text
4
5
6
```

The count expression is evaluated once even when it contains a call. *(Observed: a count `f()` that prints `c` prints it once.)*

### 9.6 While loops
`while cond { body }` evaluates `cond` before each iteration, starting with the first. If `cond` is `false`, the body does not run. Otherwise the body runs and the condition is evaluated again. A `while` loop with a condition that never becomes `false` does not terminate; the VM stops it with an execution-limit error (see [Section 13.5](#135-execution-limits)).

### 9.7 Return behavior

`return` leaves the current function.

- In a `Unit` function, `return` with no value is the only legal form.
- In a non-`Unit` function, `return expr` MUST supply a value of the declared return type, and a bare `return` is an error.
- `return` in `main` is an error: `'return' can only be used inside a function`.
- Statements after a `return` in the same block are allowed and never run. *(Observed.)*

### 9.8 Main execution

`main` runs as described in [Section 13.2](#132-program-startup-and-main-execution). Its variables exist only while `main` runs.

### 9.9 Control-flow analysis

The only control-flow analysis is the structural rule for functions in [Section 10.4](#104-return-validity). There is no reachability analysis for statements, no definite-assignment analysis, and no dead-code diagnostics.

### 9.10 Invalid control-flow situations

| Situation | Result |
|---|---|
| `when` or `while` condition that is not `Bool` | compile-time type error |
| `loop` count that is not `Int` | compile-time type error |
| `return` outside a function | compile-time error |
| non-`Unit` function that may finish without a return | compile-time error |
| `while` that never becomes false | runtime error: execution step limit exceeded |
| recursion deeper than the call-depth limit | runtime error: call stack overflow |

---

## 10. Functions

### 10.1 Declaration

```apxl
apolix "Functions" {
    fn area(width: Int, height: Int) -> Int {
        return width * height
    }

    fn report(label: Text, value: Int) -> Unit {
        out(label + ": " + to_text(value))
        return
    }

    main {
        report("area", area(3, 4))
    }
}
```

```text
area: 12
```

A declaration has the form `fn name(p1: T1, …, pn: Tn) -> R { body }`. The parameter list MAY be empty. A trailing comma is a syntax error. A line feed is not allowed between `)` and `->`, but it IS allowed between the return type and the body's `{`. *(Observed.)*

### 10.2 Function name rules

- A function name is an identifier.
- Function names MUST be unique within the program. A duplicate is an error: `function 'f' is already declared`.
- `to_text` MUST NOT be declared. A declaration named `to_text` is an error.
- A function name and a variable name MAY coincide ([Section 4.4](#44-identifiers)).

### 10.3 Parameters

- Each parameter has a name and a type, and its type MUST be one of the core types. An unknown or unsupported type is an error.
- Parameter names MUST be unique within the parameter list.
- Parameters are immutable. Assigning to one is an error.
- A parameter's type MUST exactly match the argument type at every call.

### 10.4 Return validity

A function whose return type is not `Unit` MUST contain a return in a structural sense. The analyzer accepts a body if either:

1. it contains a `return` statement at its top level, anywhere in the sequence of statements, even if later statements follow (which are never reached); or
2. it contains a `when` statement whose `then` branch and `else` branch are both non-empty and each contains a `return` by the same rule.

A loop never counts as a return, because its body may run zero times. Nested `when` statements are checked by the same rule recursively. This is not full path analysis. A function that returns on all paths but is not structurally recognized is still rejected.

```apxl-invalid
# Error: function 'value' may finish without returning a value
apolix "Bad" {
    fn value(flag: Bool) -> Int {
        when flag { return 1 }
    }
    main { }
}
```

```apxl
apolix "Complete" {
    fn value(flag: Bool) -> Int {
        when flag { return 1 } else { return 2 }
    }
    main { out(value(false)) }
}
```

```text
2
```

### 10.5 Invocation and argument validation

A call to a declared function is checked in this order by the analyzer:

1. the callee is a simple name of a declared function, or `to_text`;
2. the argument count equals the parameter count;
3. each argument type equals its parameter type.

A call with the wrong number of arguments is a compile-time error: `function 'f' expects 2 argument(s), got 1`.

### 10.6 Recursion

Recursion is supported. A function's signature is registered before any body is checked, so calls to functions declared later, and calls from a function to itself, are valid. The VM keeps call frames on an explicit stack, so deep recursion produces a defined runtime error rather than a host stack overflow. The depth limit is in [Section 13.5](#135-execution-limits).

### 10.7 Scope inside functions

A function sees its own parameters and locals, the built-in `to_text`, and other declared functions. It does not see variables of `main` ([Section 7.7](#77-scope-rules)).

```apxl-invalid
# Error: undefined variable 'x'
apolix "Bad" {
    fn read() -> Int { return x }
    main {
        let x := 1
        out(read())
    }
}
```

### 10.8 Return semantics

A `return expr` evaluates `expr`, leaves the function, and gives the value to the caller. A call used as an expression yields that value. A `Unit` function returns no value. A call statement discards its result, including a non-`Unit` result. *(Observed: `f();` with an `Int` result is accepted.)*

### 10.9 Runtime call behavior

A call transfers control to the callee's entry block with the arguments bound to its parameters. The callee's frame is popped when it returns. A call that would make more than 10,000 frames active is a runtime error ([Section 13.5](#135-execution-limits)).

### 10.10 Unsupported function forms

The following are **explicitly unsupported** in ALS 0.2: closures, anonymous functions (`fn() -> T { … }` in an expression is a syntax error), first-class functions (a function name used as a value), nested function declarations, default and named arguments, variadic functions, overloading, generics, and member or method calls.

---

## 11. Text and Unicode semantics

### 11.1 Representation

A `Text` value is a sequence of Unicode scalar values. Source text is UTF-8, and `Text` values are UTF-8 in memory. A `Text` value MAY contain the NUL character (U+0000), which is preserved through concatenation, comparison, and output.

### 11.2 String literals

String literals follow [Section 4.7.3](#473-string-literals) and [Section 4.8](#48-escape-sequences). A string literal's value is the sequence of characters between the quotes, with escapes replaced.

### 11.3 Concatenation

`Text + Text` produces a `Text` containing all characters of the left operand followed by all characters of the right operand. Concatenation is the only `Text` operator that produces `Text`.

### 11.4 Text comparison

Ordering on `Text` is by Unicode code point. Two texts are compared position by position. The first differing code point decides the result; if one text is a prefix of the other, the shorter text is less. *(Observed: `"a" < "B"` is `false`; `"apple" < "apples"` is `true`; `"é" > "z"` is `true`.)*

Equality compares the full sequences of code points.

### 11.5 Output

`out` writes a `Text` value exactly as stored: without quotes, with any escaped characters present as their raw characters. A carriage return or NUL is written as that byte. *(Observed: `out("a\rb")` writes bytes `a`, CR, `b`, LF.)*

### 11.6 Unicode handling

- The language does not normalize text. `é` as one code point and `é` as two code points are different values.
- Grapheme clusters are not defined. The language does not interpret combining marks, emoji sequences, or other multi-code-point characters.
- Column numbers in diagnostics count Unicode scalar values ([Section 16.4](#164-positions)).

### 11.7 Invalid text

The reference CLI rejects a source file that is not valid UTF-8 when it reads the file, before lexing, and exits with status 2. Within a valid program, `Text` values are always valid UTF-8, so no runtime text-encoding error exists.

### 11.8 Indexing and slicing

`Text` has **no** indexing, slicing, length, or iteration in ALS 0.2. `s[0]` and any similar form is a syntax error. A future design must decide whether indices count code points or bytes. This question is open, and no proposal is accepted (see [Section 22](#22-future-language-evolution-non-normative)).

---

## 12. Numeric semantics

### 12.1 Integer type

- `Int` is a **signed 64-bit two's-complement integer**, with values from −9223372036854775808 to 9223372036854775807.
- Every arithmetic result MUST be representable as `Int`. If it is not, the operation is a runtime error: `integer overflow`. There is no wrapping.
- Overflow applies to `+`, `-`, `*`, unary `-`, and the division or remainder of the most negative value by −1.

```apxl-runtime-error
# Runtime error: integer overflow (at the division)
apolix "Overflow" {
    main {
        var m: Int := -9223372036854775807 - 1
        out(m / -1)
    }
}
```

### 12.2 Integer division and remainder

- `/` on `Int` truncates toward zero: `7 / -2` is `-3`, and `-7 / 2` is `-3`.
- `%` on `Int` gives the remainder with the sign of the dividend: `-7 % 3` is `-1`.
- A zero divisor is a runtime error: `division by zero`.

```apxl
apolix "IntDiv" {
    main {
        out(7 / -2)
        out(-7 / 2)
        out(-7 % 3)
    }
}
```

```text
-3
-3
-1
```

### 12.3 Real type

- `Real` is an **IEEE-754 binary64** number: 64-bit, round-to-nearest-even.
- Arithmetic on `Real` values follows IEEE-754 binary64 operations, as performed by the reference implementation's 64-bit floating-point operators.
- `Real` division by zero, and `%` by zero, is a runtime error: `division by zero`. This applies even when the dividend is zero, because the division is rejected before it is performed.
- `Real` `%` gives the remainder with the sign of the dividend: `-5.5 % 2.0` is `-1.5`.
- Negative zero is a value. `-0.0` prints as `-0.0`.

### 12.4 Non-finite values

A `Real` result that is infinite or NaN MUST raise a runtime error: `Real value is not finite (out of range)`. Because literals are finite and non-finite results are errors, no `Real` value in a running program is infinite or NaN.

```apxl-runtime-error
# Runtime error: Real value is not finite (out of range)
apolix "Range" {
    main {
        var x: Real := 1.0
        loop 400 times {
            x <- x * 10.0
        }
        out(x)
    }
}
```

```apxl-runtime-error
# Runtime error: division by zero (a zero Real divisor is also an error)
apolix "ZeroDiv" {
    main {
        out(1.0 / 0.0)
    }
}
```

### 12.5 Mixed numeric operations

Mixed `Int` and `Real` arithmetic converts the `Int` operand to binary64 first, then applies the `Real` operation. Integers with magnitude above 2^53 may be rounded by this conversion.

### 12.6 Numeric conversions

- **Implicit:** only the promotion of `Int` to `Real` inside arithmetic ([Section 8.6](#86-numeric-promotion)).
- **Explicit:** none. There is no `Int`-to-`Real` or `Real`-to-`Int` conversion function. `to_text` produces `Text` and is not a numeric conversion.

### 12.7 Integer and real output format

- `Int` prints as a decimal integer with a leading `-` when negative.
- `Real` prints as the shortest decimal form that reads back as the same binary64 value, written in positional notation without an exponent. If that form has no decimal point, `.0` is appended. Negative zero prints as `-0.0`.

```apxl
apolix "RealOut" {
    main {
        out(6.0)
        out(0.1 + 0.2)
        out(1000000000000000000000.0 * 10.0)
        out(0.0000001)
    }
}
```

```text
6.0
0.30000000000000004
10000000000000000000000.0
0.0000001
```

---

## 13. Runtime semantics

### 13.1 Separation of language and implementation

This section states language-visible behavior. Limits that depend on the reference VM are called out in [Section 13.5](#135-execution-limits) and listed as open in [Appendix B](#appendix-b-unresolved-questions-and-documentation-discrepancies).

### 13.2 Program startup and main execution

1. The source is compiled: lexed, parsed, analyzed, lowered to IR and bytecode, and verified. Any compile-time error stops the process before `main` runs.
2. Execution starts at the first statement of `main`.
3. Statements run in order. A statement that fails stops the program at that point with a runtime error.
4. When `main` completes, the program ends with exit status 0.

A program that contains no `main`, or that has a compile-time error, does not run and produces no program output.

### 13.3 Function calls

Calls are made as described in [Section 10.9](#109-runtime-call-behavior). Each call creates a new frame with fresh local storage. A call's arguments are evaluated before the call is made, from left to right.

### 13.4 Runtime values

The runtime values are `Int`, `Real`, `Text`, and `Bool`. There is no `Unit` runtime value and no reference, object, or heap value visible to programs. Binding a `Text` value to a variable stores the value itself, so later changes to the variable do not affect other variables. *(Copying is how the reference VM implements this; the observable rule is what is normative.)*

### 13.5 Execution limits

The reference VM enforces two limits. Both are defaults of the VM; they are not language-level numbers in ALS 0.2, and their status is an open question (see U-11).

| Limit | Default | Exceeding it |
|---|---|---|
| Active call frames, including `main` | 10,000 | `call stack overflow: more than 10000 nested calls` |
| VM dispatch steps per run (one per instruction or block terminator) | 10,000,000 | `execution step limit exceeded (10000000)` |

Observed boundary for call frames: a recursive function that makes one frame per call, called as `d(9998)` from `main`, succeeds (10,000 frames including `main`). `d(9999)` fails.

### 13.6 Runtime errors

A runtime error stops the program. Its message and the position of the failing operation are reported. Runtime errors are defined in this document by the conditions below.

| Condition | Message (reference implementation) |
|---|---|
| `Int` overflow in `+`, `-`, `*`, unary `-`, `/`, `%` | `integer overflow` |
| Zero divisor for `/` or `%` on `Int` or `Real` | `division by zero` |
| `Real` result that is infinite or NaN (an out-of-range real literal is a compile-time error instead) | `Real value is not finite (out of range)` |
| Call frame limit exceeded | `call stack overflow: more than 10000 nested calls` |
| Dispatch step limit exceeded | `execution step limit exceeded (10000000)` |


### 13.7 Output behavior

`out` writes to standard output. Each `out` writes exactly one value followed by a line feed. Output produced before a runtime error remains written. Standard error is used only for diagnostics and runtime error reports.

### 13.8 Runtime termination

A program terminates when `main` completes (normal termination), when a runtime error occurs, or when a limit is exceeded. No other termination condition exists in ALS 0.2.

### 13.9 Bytecode verification before execution

The reference VM verifies the bytecode before it runs any instruction. A program that fails verification does not run. This check is part of the reference pipeline; a program that compiles from source has already passed it. Verification covers register and local references, call targets, and control-flow structure ([Section 18](#18-bytecode-and-source-compatibility)).

---

## 14. Memory model and resource management

### 14.1 Current status

**No memory management beyond ordinary VM storage exists in ALS 0.2.** The repository contains:

- `docs/MEMORY_MODEL.md`: a design proposal. It is not implemented.
- `crates/apolix-memory`: a placeholder that states "No collector is implemented yet".
- `crates/apolix-runtime` and `crates/apolix-types`: one-line placeholders.

No garbage collector, no finalizers, no resource handles, and no cleanup code exist.

### 14.2 Design goals (proposed)

The proposal in `MEMORY_MODEL.md` is:

- tracing garbage collection for ordinary managed objects such as strings, lists, maps, and references;
- deterministic cleanup for external resources (files, sockets, locks), whose lifetime does not depend on when a collector runs;
- scoped resource handling or ownership-aware resource values; and
- no claim of complete memory safety until it is established by tests.

### 14.3 Values in ALS 0.2

Every value in ALS 0.2 is an `Int`, `Real`, `Bool`, or `Text`. No program can create a reference to a value, so a program cannot observe whether two variables share storage. Because no reference values exist, no object lifetime questions arise for 0.2 programs.

### 14.4 Resource ownership and cleanup

ALS 0.2 has no resources. No program can open a file, connection, or lock. No cleanup requirement applies.

### 14.5 Safety goals

The goals for future versions are: no use-after-free in safe programs, no double release of managed resources, and defined cycle collection and finalization behavior. None of these is established for ALS 0.2, and this document makes no memory-safety claim for any program beyond the fact that Apolix programs cannot name memory directly.

### 14.6 Open design questions

These are listed in `MEMORY_MODEL.md`: which values are managed references and which are resource handles; whether finalizers are allowed; how cycles are collected; how concurrency interacts with collection; and whether deterministic scopes are syntax or library constructs.

---

## 15. Built-in functions and standard environment

### 15.1 Built-in functions

ALS 0.2 has exactly one built-in function.

#### `to_text(value)`

| Property | Rule |
|---|---|
| Arguments | Exactly one. |
| Accepted argument types | `Int`, `Real`, `Bool`, `Text`. |
| Return type | `Text`. |
| Invalid argument type | Compile-time error: `'to_text' cannot convert a value of type Unit`. |
| Wrong argument count | Compile-time error: `'to_text' expects 1 argument(s), got 0`. |
| Redefinition | Compile-time error: `'to_text' is a built-in function and cannot be redefined`. |

The text form of each accepted type is the same as its output form ([Section 12.7](#127-integer-and-real-output-format), [Section 11.5](#115-output)). `to_text(true)` is `"true"`, `to_text(2.5)` is `"2.5"`, and `to_text(3.0)` is `"3.0"`.

### 15.2 Statements that look like functions

`out(expr)` is a statement, not a function. It is not available in expressions.

### 15.3 Standard environment

No other built-in names exist. Calling any other name is an error (`unknown function 'input'`). There is no standard input, file, network, time, random, math, or string library in ALS 0.2. Such facilities are listed as proposals in [Section 22](#22-future-language-evolution-non-normative) and are not usable.

### 15.4 Proposed standard library

Proposed areas, none implemented: collections, text processing, math, input and output beyond `out`, file access, time. No names or signatures are standardized in this document.

---

## 16. Errors and diagnostics

### 16.1 Error categories

| Category | When reported | Stops before execution? |
|---|---|---|
| Lexical error | Lexing | yes |
| Syntax error | Parsing | yes |
| Semantic / type error | Semantic analysis | yes |
| IR lowering error | IR lowering (after analysis) | yes |
| Bytecode lowering error | Bytecode lowering | yes |
| Runtime error | VM execution | no (stops the run) |
| Invalid bytecode | Verifying a bytecode file or program | yes |

Compile-time errors are all errors in the first five rows. A program that has one or more compile-time errors does not run.

### 16.2 Compile-time diagnostics

Each compile-time error has a source position and a message. The CLI prints:

```text
<path>:<line>:<column>: error: <message>
    <source line>
    <caret under the column>
<n> error(s) found
```

The exit status is 1. Messages are not normative; their categories and positions are.

### 16.3 Runtime diagnostics

A runtime error prints:

```text
<path>:<line>:<column>: runtime error: <message>
    <source line>
    <caret>
```

The exit status is 1. Output written before the error remains written.

### 16.4 Positions

- Line numbers and column numbers are **1-based**.
- A column counts **Unicode scalar values** from the start of the line. For example, in `"ééé" + nope`, the column of `nope` counts each `é` as one.
- A tab counts as one column. A carriage return does not start a new line.
- A source span is a half-open range of UTF-8 byte offsets, from the start offset inclusive to the end offset exclusive, together with the line and column of both ends.

*(Observed: a reported column after three `é` characters counts them as three.)*

### 16.5 Error collection

- All lexical errors in a file are reported together.
- Syntax errors are recovered at statement and block boundaries, so several errors may be reported. Later errors can be consequences of earlier ones, so a single mistake may produce several diagnostics.
- Semantic analysis reports all of its errors together.
- Lowering stops at the first stage that fails.

### 16.6 Expected diagnostics (examples)

| Program | Message (category) |
|---|---|
| `let x: Int := "a"` | compile-time type error: initializer has type Text; expected Int |
| `f(1, 2)` with a one-parameter `f` | compile-time: function 'f' expects 1 argument(s), got 2 |
| `out(1 +)` | syntax error: expected expression |
| `let x := 1` then `x <- 2` | compile-time: 'x' is immutable and cannot be reassigned |
| `1 / 0` | runtime error: division by zero |

### 16.7 Known diagnostic gaps

- As of ALS 0.2.1, `apolix check` and `apolix run` agree on program validity. The checks that earlier ran only during IR lowering now run during semantic analysis (see Appendix C).
- An out-of-range real literal is a compile-time error (ALS 0.2.1).
- Some diagnostics are cascades of an earlier mistake (for example, a reserved word used as a name produces several errors).

---

## 17. Execution and compiler architecture

### 17.1 Pipeline

```text
.apxl source
  ↓  lexer                       (tokens, spans, lexical errors)
  ↓  core parser                 (CoreProgram AST, syntax errors)
  ↓  semantic analysis           (types, scopes, returns, semantic errors)
  ↓  typed IR lowering           (basic blocks, typed values, IR errors)
  ↓  bytecode lowering           (bytecode program, bytecode errors)
  ↓  bytecode verification       (structure, types, CFG, SSA dominance)
  ↓  Apolix VM                   (execution, runtime errors)
  ↓  execution
```

### 17.2 Terminology

- **Source language:** the language defined by this document.
- **Compiler frontend:** the lexer, parser, and semantic analyzer.
- **Intermediate representation (IR):** typed basic blocks that are the output of IR lowering. It is an implementation artifact, not a language.
- **Bytecode:** a lowered, verified representation of the IR as a program of instructions and blocks.
- **Virtual machine (VM):** the reference interpreter of verified bytecode.
- **Runtime:** the VM together with its error and limit behavior.
- **Future native backend:** a planned compiler from verified bytecode or IR to machine code (LLVM is the planned target). It is not implemented.

### 17.3 Native backend requirement

A future native backend MUST preserve the observable behavior of this specification: output, exit status, and runtime errors for every program. It MUST pass the conformance suite described in [Section 21](#21-conformance-requirements). Its performance and internal representation are free.

### 17.4 Independence from Rust

Rust data types, error enums, crate structure, and the exact wording of messages are not language rules. Where a language rule depends on a number type, the rule is the binary64 or 64-bit integer behavior defined here.

---

## 18. Bytecode and source compatibility

### 18.1 Relationship between `.apxl` and `.apxb`

`.apxl` is source text in the language defined here. `.apxb` is a binary container that holds a lowered, verified bytecode program. Compiling `.apxl` produces a bytecode program, which the library can encode to `.apxb` and decode again. The current CLI does not perform either step.

### 18.2 Two versions

- **Language specification version:** ALS 0.2.1 (this document; revises ALS 0.2).
- **APXB format version:** defined separately by `docs/BYTECODE_SPEC.md`. The current encoder writes APXB version 2 (called "0.2" in the repository). The decoder accepts APXB versions 1 and 2. APXB versions are independent of ALS versions.

### 18.3 Bytecode format reference

The binary layout (header, magic `APXB`, version, reserved flags, payload length, CRC-32 checksum), size limits, and validation rules are defined in `docs/BYTECODE_SPEC.md`. This document does not duplicate them. The CRC-32 detects accidental corruption only; it is not a signature and does not establish trust.

### 18.4 Compatibility rules

- A program that compiles under ALS 0.2 SHOULD keep compiling under later 0.x versions unless a breaking change is documented.
- The decoder accepts APXB versions 1 and 2, as stated in `BYTECODE_SPEC.md`. Files with any other version MUST be rejected.
- No compatibility promise is made for 1.0 until its policy is approved.

---

## 19. Unsupported features

The table classifies each feature. Each row states what the parser, the semantic analyzer, and the runtime do, as checked by the audit. A proposal is not implementation.

Key: **Parser** = accepted by the parser; **Semantics** = accepted by analysis; **Runtime** = executes.

| Feature | Parser | Semantics | Runtime | Status | Observed result |
|---|---|---|---|---|---|
| Arrays and list literals `[1, 2]` | no | — | — | Explicitly unsupported | syntax error: expected expression |
| Indexing `a[0]` | no | — | — | Explicitly unsupported | syntax error |
| Lists, maps, sets | no | — | — | Explicitly unsupported | no syntax |
| Tuples `(1, 2)` | no | — | — | Explicitly unsupported | syntax error |
| User-defined data types (`structure`, `class`) | no | — | — | Explicitly unsupported | keywords reserved; syntax error |
| Named types such as `Point` | yes | no | — | Explicitly unsupported | unknown type error |
| Optional and nullable types, `null` | no | — | — | Explicitly unsupported | `null` and `Int?` are errors |
| Generics, `List<Int>` | no | — | — | Explicitly unsupported | syntax error |
| Pattern matching, `match` | no | — | — | Explicitly unsupported | `match` is an ordinary identifier; syntax error |
| Member access `a.b` | no | — | — | Explicitly unsupported | syntax error |
| Closures and anonymous functions | no | — | — | Explicitly unsupported | syntax error: expected expression |
| Modules and imports | no | — | — | Explicitly unsupported | syntax error at top level |
| Exception handling (`attempt`) | reserved | — | — | Explicitly unsupported | syntax error |
| Asynchronous operations (`async`) | no | — | — | Explicitly unsupported | syntax error |
| Concurrency | no | — | — | Explicitly unsupported | no syntax |
| Standard input | no | — | — | Explicitly unsupported | `unknown function 'input'` |
| File handling | no | — | — | Explicitly unsupported | no library |
| HTTP and networking | no | — | — | Explicitly unsupported | no library |
| Web DSL | no | — | — | Proposed | design only (`docs/WEB_DESIGN.md`) |
| Indexing and slicing of `Text` | no | — | — | Explicitly unsupported | syntax error |
| Block comments `/* */` | no | — | — | Explicitly unsupported | syntax error |
| Character literals `'a'` | no | — | — | Explicitly unsupported | lexical error |
| Hex, binary, exponent numerals | no | — | — | Explicitly unsupported | syntax error |
| Ternary `?:`, bitwise `& \| ^`, compound `+=`, `break`, `else when` | no | — | — | Explicitly unsupported | syntax or lexical error |
| `and` / `or` with short-circuit evaluation | yes | yes | eager | Implemented and supported (eager); short-circuit is Proposed | both operands are always evaluated |
| Garbage collector | — | — | — | Proposed | placeholder crate only |
| Deterministic resource cleanup | — | — | — | Proposed | not implemented |
| Native (LLVM) code generation | — | — | — | Proposed | not implemented |
| `Byte` type | parsed | rejected | — | Partially implemented | reserved; not usable |
| `Unit` as parameter, variable, or value | parsed | rejected | — | Partially implemented | return type only; see 7.4 |

Features marked **Explicitly unsupported** MUST NOT be described as implemented. A program that uses one is invalid.

---

## 20. Versioning and compatibility

### 20.1 Current version

This document describes **ALS 0.2.1**, a maintenance revision of ALS 0.2. It is a pre-1.0 specification. Its status is draft and it is not frozen.

### 20.2 Provisional syntax

Full Syntax and Dot Syntax are **supported but provisional** and are candidates for 1.0 (see `SYNTAX_STATUS.md`). The legacy v0.1 `project`/`begin`/`finish`/`display` syntax is compatibility-only in the legacy parser API. The CLI does not accept it (observed: `expected 'apolix' at the start of the file`).

### 20.3 Breaking changes

During 0.x a breaking change to syntax or semantics MAY occur, but it MUST be documented in the specification and release notes, with the affected examples and a migration note.

### 20.4 Deprecation policy

A supported feature may be deprecated with a documented reason and a migration path. Removal requires a separate approved decision. No removal date is set for any feature.

### 20.5 Compatibility requirements

- A change to supported syntax MUST update this document, `FORMAL_GRAMMAR.md`, the examples, and conformance tests in the same change.
- A feature becomes supported only after the lexer, parser, analyzer, IR, bytecode, VM, tests, and documentation all support it.

### 20.6 Specification updates

Each change to this document MUST state the ALS version it targets and update the audit baseline (commit and date) in the header.

### 20.7 APXB version independence

APXB format versions are independent of ALS versions. An ALS version change does not imply an APXB change, and the reverse.

---

## 21. Conformance requirements

### 21.1 What conformance means

An implementation conforms to ALS 0.2.1 if, for every program in its test suite and for every program the specification covers, its behavior matches this document for:

- lexical behavior ([Section 4](#4-lexical-specification)) and grammar ([Section 6](#6-formal-grammar));
- type checking, scope, and return validity ([Sections 7, 9, 10](#7-type-system));
- operator and numeric semantics ([Sections 8, 12](#8-expressions-and-operators));
- text semantics ([Section 11](#11-text-and-unicode-semantics));
- control flow ([Section 9](#9-statements-and-control-flow));
- function behavior ([Section 10](#10-functions));
- runtime behavior and error conditions ([Section 13](#13-runtime-semantics)); and
- error reporting categories and positions ([Section 16](#16-errors-and-diagnostics)).

### 21.2 Test categories

A conformance suite MUST include:

- **Positive tests:** valid programs with the expected output and exit status.
- **Negative tests:** invalid programs that MUST be rejected, with the correct category and position.
- **Boundary tests:** `Int` limits (`9223372036854775807`, overflow by one), `Real` overflow to non-finite, recursion at the call-frame boundary, zero and negative loop counts, empty `main`, and empty `Text` values.
- **End-to-end tests:** source → output, including runtime error reports.

### 21.3 Existing coverage

The repository test suite (`cargo test --workspace`) passed 107 tests at this baseline. It covers lexing, parsing, semantic checks, IR and bytecode verification, execution, limits, examples, malformed bytecode, and CLI snippets. Several behaviors in this document were verified only by audit probes and are marked *(observed)*. These are candidates for new tests.

### 21.4 Backend conformance

Any future backend MUST pass the same conformance suite as the VM and MUST match its observable behavior, as set out in `NATIVE_BACKEND_CONFORMANCE.md`.

---

## 22. Future language evolution (non-normative)

This section describes proposals. **None of the items below is part of ALS 0.2.** A proposal MUST NOT be used in a program that is expected to compile with the current compiler.

| Area | Proposals | Status |
|---|---|---|
| Collections | arrays, lists, maps, sets, tuples | Proposed |
| Advanced type system | optional types, user-defined types, generics, explicit numeric conversions | Proposed |
| Error propagation | structured error handling (`attempt`/`recover` keywords reserved) | Proposed |
| Short-circuit evaluation | `and` and `or` skip the right operand | Proposed semantic change (see ROADMAP) |
| Text indexing | indexing and slicing, with a decision on code points versus bytes | Proposed; design question open |
| Modules and imports | multiple source files | Proposed |
| Standard library | input, output beyond `out`, math, text, files, time | Proposed |
| Memory management | tracing GC and deterministic resource cleanup | Proposed |
| Concurrency | not designed | Proposed |
| Native compilation | LLVM backend | Proposed |
| Web development | Web DSL (`WEB_DESIGN.md`) | Proposed |

Proposals MUST NOT change the definition of ALS 0.2.

---

## Appendix A. Evidence and validation

### A.1 Files inspected

- Read in full: `README.md`, `docs/LANGUAGE_SPEC.md` (previous version), `CORE_LANGUAGE_BASELINE.md`, `FORMAL_GRAMMAR.md`, `LEXICAL_SPEC.md`, `CORE_SYNTAX.md`, `SYNTAX.md`, `SYNTAX_STATUS.md`, `TYPE_SYSTEM.md`, `RUNTIME_SEMANTICS.md`, `MEMORY_MODEL.md`, and `BYTECODE_SPEC.md`. `ROADMAP.md` was read for its section headings and checkboxes only.
- Searched by keyword, not read in full: `IR_SPEC.md`, `NATIVE_BACKEND_CONFORMANCE.md`, `CORE_AST.md`, and `ARCHITECTURE.md`. `LANGUAGE_IDENTITY.md`, `WEB_DESIGN.md`, `LEARNING_PRINCIPLES.md`, `language-expansion-foundation.md`, `CONTRIBUTING.md`, and `SECURITY.md` were not read. The CI workflow in `.github/workflows/ci.yml` was not read.
- Source: `apolix-lexer` (keyword table, scanner, number, string, and identifier logic), `apolix-parser` `core.rs` (program, function, type, block, statement, Dot, and expression logic), `apolix-semantics` `core.rs` (analyzer), `apolix-ir` (loop, while, call, and literal lowering), `apolix-vm` (execution, arithmetic, display, limits), `apolix-compiler` (pipeline), `apolix-cli` (commands, diagnostics, exit codes), and the three placeholder crates (`apolix-memory`, `apolix-runtime`, `apolix-types`).
- Tests: every test file in the workspace was run; the sources of test modules were read for the analyzer and compiler.
- Examples: all five files in `examples/`.

### A.2 Checks actually run

- `cargo test --workspace`: all test targets passed; 107 tests in total across the workspace, 0 failures.
- `cargo build -p apolix-cli`: built successfully.
- Audit probes: about 170 small programs were run through `apolix run` and `apolix check`. They cover each behavior marked *(observed)* in this document.
- `apolix run` on each of the five bundled examples: all exit 0 with the expected output.
- Validation of this document's examples: every fenced example was extracted and run. The 33 examples comprise 18 `apxl` programs, 12 `apxl-invalid` programs, and 3 `apxl-runtime-error` programs. All 33 behaved as stated, with the intended error message for each invalid example. Internal links: all 62 resolve to headings.
- At the baseline audit (commit `c1b7367`), neither the repository test suite nor the examples were modified, and no commit or push was made. Later ALS 0.2.1 changes to tests and code are listed in Appendix C; they are local commits on `fix/als-0.2.1-consistency` and are not pushed to `origin`.

### A.3 Baseline identity

Repository commit `c1b7367`, branch merged via PR #23. The Rust toolchain used was `cargo 1.100.1` with the repository's `rust-toolchain.toml` channel `stable`.

---

## Appendix B. Unresolved questions and documentation discrepancies

These items cannot be settled by the implementation or the existing documents alone. Each needs a project-owner decision. Until then, this document records the observed behavior and labels it.

| ID | Topic | Observed behavior | Discrepancy or risk | Decision needed |
|---|---|---|---|---|
| U-1 | Dot commands inside Full Syntax blocks | Accepted. | Resolved in ALS 0.2.1: documented as part of `statement` in `FORMAL_GRAMMAR.md` and §6.2. | — |
| U-2 | `check` versus `run` | Disagreed before ALS 0.2.1. | Resolved: checks moved into semantic analysis, with regression tests in `apolix-compiler`. | — |
| U-3 | Out-of-range real literal | Was a runtime error. | Resolved: compile-time error in ALS 0.2.1. | — |
| U-4 | Newline between `main` and `{` | Error. A function declaration accepts the newline. | Inconsistent rule for block openers. `when`, `loop`, and `while` accept it. | Decide one rule for all block openers. |
| U-5 | Lowercase type aliases | `text` and `unit` are accepted; `byte` parses then fails analysis; `integer`, `decimal`, `boolean` are reserved but rejected. | Resolved by documentation: these spellings are kept as they are and listed in §4.5 and §7.1. No new aliases are added. | — |
| U-6 | `Unit` as a declared type | Was accepted for parameters and variables. | Resolved in ALS 0.2.1: rejected for parameters and variables. Still allowed as a return type. | — |
| U-7 | Zero and negative loop counts | Body runs zero times. | Behavior is not documented or tested. | Confirm and add a test. |
| U-8 | Literal `-9223372036854775808` | Rejected as out of range. Only computable. | Limits expressible values. | Accept with unary-minus folding, or keep and document. |
| U-9 | `<-` token hazard | `a<-1` is assignment. | Surprising for readers who expect `a < -1`. | Require spacing, or change the token. |
| U-10 | Reserved legacy words | About 40 reserved words (for example `to`, `as`, `error`, `field`, `display`) cannot be identifiers. | Restricts names for no current meaning. | Release unused words before 1.0, or keep them. |
| U-11 | Execution limits as language contract | 10,000 frames and 10,000,000 dispatch steps are VM defaults. | A native backend may count differently, so the limits are not portable. | Decide whether limits are part of the language, and in what units. |
| U-12 | Int versus Real equality | `1 == 1.0` is a type error, while `1 + 1.0` is allowed. | Possibly surprising; may be intended. | Confirm. |
| U-13 | Eager `and` and `or` | Both operands evaluated. | Documented as a roadmap item, and an explicit decision is still open. | Decide on short-circuit semantics. |
| U-14 | Unused call results | `f();` discards a non-`Unit` result silently. | May hide mistakes. | Confirm or add a warning category. |
| U-15 | Dot `.e` lookahead diagnostics | After a `.c` block, `.else` reports two diagnostics at the same position (`expected command after '.'` and `expected a Dot Syntax command letter`), then reparses the same tokens and reports more. | Duplicate and cascading diagnostics. The parser's `.e` check records errors even when it backtracks. | Suppress errors during the `.e` lookahead. |
| U-16 | Program name effect | None at runtime; stored in bytecode. | Whether names should be visible is not decided. | Confirm. |

---

*End of ALS 0.2.1.*

---

## Appendix C. Changes in ALS 0.2.1 and open decisions

This appendix records the maintenance revision that produced ALS 0.2.1. It changes diagnostics and documentation only. It adds no language features, and the bytecode format remains version 2.

### C.1 Changes made

| Area | Change | Evidence |
|---|---|---|
| Analyzer | A `Unit` call used as a value is reported during semantic analysis, not only during IR lowering. | `apolix-semantics/src/core.rs`; test `check_and_compile_agree_on_validity`. |
| Analyzer | An integer literal outside the signed 64-bit range is a compile-time error reported by `check` and `run`. | `apolix-semantics/src/core.rs`; test `boundary_literals_are_diagnosed_by_check_not_only_by_run`. |
| Analyzer | A real literal that is not finite in binary64 is a compile-time error. | `apolix-semantics/src/core.rs`. |
| Analyzer | A parameter or variable declared with type `Unit` is rejected. `Unit` remains valid as a return type. | Test cases `unit-param` and `unit-var`. |
| Tests | Added a table of programs whose validity `check` and `compile` must agree on, including a Dot command inside a Full Syntax block and the literal `-9223372036854775808`. | `apolix-compiler/src/lib.rs`. |
| Docs | `dot_statement` added to `statement` in `FORMAL_GRAMMAR.md`; literal-range, `Unit`, and known-gap text updated in `CORE_LANGUAGE_BASELINE.md` and `TYPE_SYSTEM.md`. | Local commits `c15682f` and `6a4b7d1` on branch `fix/als-0.2.1-consistency`. The branch is not pushed to `origin`. |

### C.2 Decisions that need the project owner

These are not implemented in 0.2.1. Each one changes language meaning, so the choice belongs to the project owner.

1. **`and` and `or` evaluation.** The current implementation is eager: both operands are always evaluated. Options are (a) keep eager evaluation and document it as normative, or (b) change to short-circuit evaluation, which changes which side effects and runtime errors can occur. (U-13)
2. **The literal `-9223372036854775808`.** It is currently rejected, because the magnitude `9223372036854775808` does not fit in `Int` before unary minus is applied. Options are (a) keep it rejected and document the gap, or (b) fold unary minus into a literal, which changes how `- <literal>` is parsed. (U-8)
3. **`Unit` in parameters and variables.** ALS 0.2.1 rejects these. This was a small, reversible decision made for consistency with the native backend contract. It needs confirmation. (U-6)

### C.3 Not changed

- No ALS 0.3 feature was added.
- The bytecode format version stays at 2, and existing compiled programs stay compatible.
- No existing test was removed or weakened.
- Semantic analysis and bytecode verification were not weakened.