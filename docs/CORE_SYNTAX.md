# Apolix Core Syntax 0.2

**Status:** provisional. The lexer, parser, and initial semantic analyzer support the documented core syntax. This is not yet an executable compiler or frozen language specification.

## Two source styles, one language

- **Dot Syntax** is a compact style for short scripts and beginners.
- **Full Syntax** is an explicit style for larger programs, functions, and typed declarations.

Both parse into the same `CoreProgram` AST and use the same semantic analyzer. They are two spellings of one language, not separate languages.

## Dot Syntax

A one-line program needs no wrapper or `main` block:

```apxl
.l "Hello world"
```

A Dot Syntax file is treated as an implicit main program.

| Command | Meaning | Example |
|---|---|---|
| `.l` | Show a value | `.l "Hello"` |
| `.v` | Declare a mutable variable with inferred type | `.v score = 0` |
| `.c` | Conditional block | `.c score > 0 { ... }` |
| `.e` | Alternative branch attached to `.c` | `.e { ... }` |
| `.w` | While loop | `.w score < 5 { ... }` |
| `.r` | Counted repeat loop | `.r 3 { ... }` |

Assignment uses `name <- expression`. A simple statement ends with a line break or semicolon. Braces delimit blocks.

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

Unknown Dot Syntax commands are parser errors. Commands such as `.i` (input), `.f` (function declaration), and `.m` are not implemented. Arithmetic uses ordinary expressions.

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

A Full Syntax file contains one `apolix` wrapper, a quoted program name, zero or more top-level functions, and exactly one `main` block.

## Statements

- `let name [: Type] := expression;` declares an immutable binding.
- `var name [: Type] := expression;` declares a mutable binding.
- `name <- expression;` assigns to an existing mutable binding.
- `out(expression);` writes a value.
- `return [expression];` returns from a function.
- `when expression { ... } [else { ... }]` selects a branch.
- `loop expression times { ... }` repeats a counted block.
- `while expression { ... }` repeats while a condition is true.

Dot Syntax `.v` is mutable, equivalent in intent to `var`. It infers the variable's type from its initial value. Full Syntax supports both `let` and `var`.

## Functions and types

```apxl
fn greet(name: Text) -> Unit {
    out("Hello, " + name);
    return;
}
```

Parameter and return types are explicit. Primitive types are `Text`, `Int`, `Real`, `Bool`, `Byte`, and `Unit`. Local declaration types may be inferred from initializers.

## Initial semantic rules

- Duplicate names in the same lexical scope are rejected; nested blocks may shadow outer names.
- `let` bindings and function parameters are immutable; `var` bindings may be reassigned.
- Assignments and function arguments require exact type matches; implicit lossy conversions are not performed.
- `Int`, `Real`, and `Byte` are numeric. Mixed numeric expressions promote to `Real` if either operand is `Real`, otherwise to `Int`.
- `+` accepts two numeric operands or two `Text` operands.
- Logical operators require `Bool`; conditions require `Bool`; repeat counts require `Int`.
- Equality requires matching operand types. Ordering comparisons accept matching numeric types or two `Text` values.
- Functions may call functions declared later in the file.
- Non-`Unit` functions must return a value on every statically recognized path. Loops do not count as guaranteed returns.
- User-defined types are not available yet.

These are the initial 0.2 rules and may be refined before the grammar is frozen.

## Expressions and precedence

Supported literals: integer, real, string, `true`, and `false`. Expressions include names, named function calls, parentheses, unary `+`, `-`, `not` / `!`, and binary operators.

From lowest to highest precedence: `or`; `and`; equality; ordering comparisons; addition/subtraction; multiplication/division/remainder; calls and unary operators. Binary operators at the same level are left-associative.

## APIs and implementation boundary

- `apolix_parser::parse_core(source)` parses Full Syntax or Dot Syntax.
- `apolix_semantics::analyze_core(&program)` checks the core AST's names, scopes, mutability, types, function calls, conditions, loop counts, and return rules.
- Legacy `parse` and `analyze` APIs remain available for v0.1.

Semantic analysis does not execute code or generate bytecode. The CLI, compiler pipeline, bytecode VM, and runtime are still future work. Arrays, maps, records, indexing, member access, lambdas, async operations, and Web UI constructs are outside this initial grammar.
