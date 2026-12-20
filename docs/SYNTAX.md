# Apolix Legacy Syntax Notes (v0.1)

**Status:** documentation for the separate legacy v0.1 parser API. This is not the grammar used by the current CLI compiler pipeline.

The current compiler accepts **Full Syntax 0.2** and **Dot Syntax 0.2**. Their implementation-aligned grammar and behavior are documented in [Core Language Baseline 0.2](CORE_LANGUAGE_BASELINE.md) and [Core Syntax 0.2](CORE_SYNTAX.md).

The legacy parser's source form begins with:

```apxl
project "ProgramName"
begin
    display "Hello"
finish
```

Its AST and parser API remain separate from the current core AST and `parse_core` API. Do not confuse the legacy syntax examples in this document with supported syntax in the current `apolix check` and `apolix run` commands.

For lexer behavior shared by the current implementation, see [Lexical Specification](LEXICAL_SPEC.md).
