# Apolix Core Syntax 0.2

**Status:** provisional and implemented by the separate \`parse_core\` parser API. It is not yet the frozen ALS grammar, type-checked, or executable.

## Program shape

\`\`\`apxl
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
\`\`\`

A file contains exactly one \`apolix\` wrapper, a quoted program name, zero or more top-level functions, and exactly one \`main\` block. The parser currently accepts the function declarations before or after the main block.

## Statements

\`\`\`apxl
let label: Text := "immutable";
var score: Int := 0;
score <- score + 10;
out(score);
return score;
\`\`\`

- \`let name [: Type] := expression;\` declares an immutable binding.
- \`var name [: Type] := expression;\` declares a mutable binding.
- \`name <- expression;\` assigns to an existing mutable binding.
- \`out(expression);\` writes a value.
- \`return [expression];\` returns from a function.
- \`when expression { ... } [else { ... }]\` selects a branch.
- \`loop expression times { ... }\` repeats a counted block.
- \`while expression { ... }\` repeats while a condition is true.

Simple statements require a semicolon or a line break. Newlines and semicolons may separate statements inside blocks.

## Functions and types

\`\`\`apxl
fn greet(name: Text) -> Unit {
    out("Hello, " + name);
    return;
}
\`\`\`

Parameter types and return types are explicit. Primitive spellings currently recognized by the lexer are \`Text\`, \`Int\`, \`Real\`, \`Bool\`, \`Byte\`, and \`Unit\`. User-defined type names are tokenized as identifiers, but are not yet defined or validated by the semantic analyzer for this grammar.

Local declaration types are optional so inference can be added. The parser only records syntax; it does not infer or validate types.

## Expressions and precedence

Supported literals: integer, real, string, \`true\`, and \`false\`. Supported expressions include names, function calls, parentheses, unary \`+\`, \`-\`, \`not\` / \`!\`, and binary operators.

From lowest to highest precedence:

1. \`or\`
2. \`and\`
3. \`==\`, \`!=\`
4. \`<\`, \`<=\`, \`>\`, \`>=\`
5. \`+\`, \`-\`
6. \`*\`, \`/\`, \`%\`
7. function call and unary operators

Binary operators at the same level are left-associative.

## Parser API and boundary

The parser crate exposes \`parse_core(source)\` for this grammar and retains \`parse(source)\` for the legacy v0.1 grammar. The two entry points intentionally return different AST models. This prevents an unfinished migration from silently changing existing programs.

The parser does not execute code, type-check expressions, enforce variable mutability, or generate bytecode. Those are later compiler stages. Arrays, maps, records, indexing, member access, lambdas, async operations, and Web UI constructs are not included in this initial grammar.
