# Apolix Core Syntax 0.2

**Status:** provisional. The separate `parse_core` parser API accepts both the full block syntax and the compact Dot Syntax. Neither syntax is yet type-checked end-to-end or executable.

## Two source styles, one language

Apolix offers two spellings for different workflows:

- **Dot Syntax** is a compact, beginner-friendly style for small scripts.
- **Full Syntax** is an explicit style for larger programs, functions, and typed declarations.

Both are intended to produce the same core AST and share one future compiler and runtime. They are not separate languages.

## Dot Syntax

A one-line program needs no wrapper or `main` block:

```apxl
.l "Hello world"
```

A Dot Syntax file is treated as an implicit main program. The currently implemented commands are:

| Command | Meaning | Example |
|---|---|---|
| `.l` | Show a value | `.l "Hello"` |
| `.v` | Declare a mutable variable with inferred type | `.v score = 0` |
| `.c` | Conditional block | `.c score > 0 { ... }` |
| `.e` | Alternative branch attached to `.c` | `.e { ... }` |
| `.w` | While loop | `.w score < 5 { ... }` |
| `.r` | Counted repeat loop | `.r 3 { ... }` |

Assignment uses the same explicit update operator as Full Syntax: `name <- expression`. A simple statement ends with a line break or semicolon. Braces delimit blocks.

Example:

```apxl
.v score = 0

.w score < 3 {
    .l score
    score <- score + 1
}

.c score == 3 {
    .l "Done"
}
.e {
    .l "Not done"
}

.r 2 {
    .l "Again"
}
```

Unknown Dot Syntax commands are parser errors. Commands such as `.i` (input), `.f` (function declaration), and `.m` (math) are not implemented in this parser version and must not be treated as supported syntax. Arithmetic is already available through normal expressions.

## Full Syntax

```apxl
apolix "FirstProgram" {
    fn add(left: Int, right: Int) -> Int {
        return left + right;
    }

    main {
        let name: Text := "Apolix";
        var total: Int := add(12, 8);
        total <- total + 1;
        out("Hello, " + name);
    }
}
```

A Full Syntax file contains exactly one `apolix` wrapper, a quoted program name, zero or more top-level functions, and exactly one `main` block. Function declarations may appear before or after `main`.

## Full Syntax statements

```apxl
let label: Text := "immutable";
var score: Int := 0;
score <- score + 10;
out(score);
return score;
```

- `let name [: Type] := expression;` declares an immutable binding.
- `var name [: Type] := expression;` declares a mutable binding.
- `name <- expression;` assigns to an existing mutable binding.
- `out(expression);` writes a value.
- `return [expression];` returns from a function.
- `when expression { ... } [else { ... }]` selects a branch.
- `loop expression times { ... }` repeats a counted block.
- `while expression { ... }` repeats while a condition is true.

## Functions and types

```apxl
fn greet(name: Text) -> Unit {
    out("Hello, " + name);
    return;
}
```

Parameter types and return types are explicit. Primitive spellings currently recognized by the lexer are `Text`, `Int`, `Real`, `Bool`, `Byte`, and `Unit`. Local declaration types are optional so inference can be implemented by semantic analysis.

## Expressions and precedence

Supported literals: integer, real, string, `true`, and `false`. Expressions include names, function calls, parentheses, unary `+`, `-`, `not` / `!`, and binary operators.

From lowest to highest precedence:

1. `or`
2. `and`
3. `==`, `!=`
4. `<`, `<=`, `>`, `>=`
5. `+`, `-`
6. `*`, `/`, `%`
7. function call and unary operators

Binary operators at the same level are left-associative.

## Parser API and boundaries

The parser crate exposes `parse_core(source)` for this grammar and retains `parse(source)` for the legacy v0.1 grammar. Both source styles feed the same `CoreProgram` AST.

The parser only validates syntax. It does not execute code, type-check expressions, enforce variable mutability, or generate bytecode. Those are later compiler stages. Arrays, maps, records, indexing, member access, lambdas, async operations, and Web UI constructs are not included in this initial grammar.
