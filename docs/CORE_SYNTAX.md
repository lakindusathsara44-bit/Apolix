# Apolix Core Syntax 0.2

**Status:** supported provisional subset; Full Syntax and Dot Syntax are both candidates for 1.0, not permanently frozen. See [Syntax Status and Compatibility Policy](SYNTAX_STATUS.md). The exact grammar is in [Formal Grammar 0.2](FORMAL_GRAMMAR.md), with semantic/runtime rules in [Core Language Baseline 0.2](CORE_LANGUAGE_BASELINE.md).

## Two source styles, one language

- **Dot Syntax** is a compact style for short scripts and beginners.
- **Full Syntax** is an explicit style for larger programs, functions, and typed declarations.

Both parse into the same `CoreProgram` AST and use the same semantic analyzer. They are two spellings of one language, not separate languages.

The core parser, semantic analyzer, typed IR, bytecode lowering, verifier, bytecode VM, and CLI execution path are implemented for the documented subset. That does not mean every keyword, type, or feature in the lexer is supported.

For exact grammar, operator precedence, type coverage, static rules, runtime behavior, and known gaps, use [Core Language Baseline 0.2](CORE_LANGUAGE_BASELINE.md). This file retains illustrative examples and design notes; the baseline is authoritative when details differ.

## Dot Syntax

A one-line program needs no wrapper or `main` block:

```apxl
.l "Hello world"
```

The compact commands are `.l` (output), `.v` (mutable inferred declaration), `.c` (conditional), `.e` (alternative branch attached to `.c`), `.w` (while loop), and `.r` (counted repeat). The Dot parser also accepts shared core statements such as `let`, `var`, `name <- value`, `out(...)`, `when`, `while`, and `loop ... times`. `.e` is not a standalone statement. Input commands, imports, and function declarations are not implemented in Dot Syntax.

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

## Important implementation boundaries

- The current CLI compiles source through `parse_core`, `analyze_core`, typed IR, bytecode verification, and the bytecode VM.
- The legacy v0.1 parser and semantic APIs remain separate.
- `Byte` is not a complete source-level runtime type; `null` is rejected by core semantic analysis.
- Arrays, maps, user-defined data types, indexing, member access, closures, async operations, modules, and Web UI constructs are not implemented.

See [Core Language Baseline 0.2](CORE_LANGUAGE_BASELINE.md) for the complete supported subset and explicit limitations.
