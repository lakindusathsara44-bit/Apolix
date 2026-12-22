# Apolix Language Identity and Core Syntax Proposal

**Document:** ALS-DESIGN-002  
**Status:** historical design proposal. Its original target syntax has since been implemented in part and superseded by [Formal Grammar 0.2](FORMAL_GRAMMAR.md), [Core Language Baseline 0.2](CORE_LANGUAGE_BASELINE.md), and the [Syntax Status and Compatibility Policy](SYNTAX_STATUS.md). Where this document conflicts with those current references, the current references take precedence.  
**Purpose:** Define a real, formally parseable programming-language design—not natural-language pseudocode.

## 1. Design decision

Apolix will use a compact, typed, block-structured syntax. It will not use unrestricted English sentences as its grammar. Source code must be unambiguous, tokenizable, parseable, type-checkable, and executable under a precisely specified runtime.

Apolix's identity should come from the consistent combination of:
- immutable values declared with let and mutable storage declared with var;
- explicit type positions with inference for local initializers;
- the <- update operator for mutation;
- typed functions and expression parsing;
- a small, regular set of control-flow forms;
- strong static checking and diagnostics;
- one core language shared by command-line, web, game, and application tooling.

These individual ideas are not claimed to be unprecedented. Originality must be demonstrated by the complete grammar, semantics, tooling, and implementation.

## 2. Canonical source shape

The proposed source file has one apolix header and one braced program body:

~~~apxl
apolix "FirstProgram" {
    main {
        let name: Text := "Apolix";
        out("Hello, " + name);
    }
}
~~~

This example illustrates the Full Syntax form that is now supported by the current 0.2 core compiler.

## 3. Core syntax

### 3.1 Bindings and mutation

~~~apxl
let title: Text := "Apolix";
let count := 3;

var score: Int := 0;
score <- score + 10;
~~~

- let creates an immutable binding.
- var creates a mutable binding.
- A type annotation may be omitted when the initializer gives one unambiguous type.
- := initializes a binding.
- <- updates an existing mutable binding.
- Reassignment to an immutable binding is a compile-time error.
- No implicit conversion may silently lose information.

### 3.2 Functions

~~~apxl
fn add(left: Int, right: Int) -> Int {
    return left + right;
}

main {
    let total := add(12, 8);
    out(total);
}
~~~

Functions have typed parameters and a declared result type. The compiler may infer local variable types, but public function signatures remain explicit in the first stable design.

### 3.3 Decisions

~~~apxl
when score >= 50 {
    out("Passed");
} else {
    out("Try again");
}
~~~

The condition must have type Bool. Both branches create lexical scopes.

### 3.4 Repetition

~~~apxl
loop 5 times {
    out("Apolix");
}

while score < 100 {
    score <- score + 10;
}
~~~

The loop count must be an integer. A while condition must be boolean. Overflow, iteration, and control-transfer rules must be specified before implementation.

### 3.5 Types

The initial built-in type names are proposed as Text, Int, Real, Bool, Byte, and Unit.

The exact integer widths, real-number representation, overflow behavior, and conversion rules are open specification decisions. They must not be left to platform-dependent behavior.

## 4. Lexical conventions

The proposal uses:
- case-sensitive identifiers;
- braces for blocks;
- semicolons to terminate simple statements;
- commas between function arguments and parameters;
- double-quoted UTF-8 strings;
- # for line comments;
- := for initialization and <- for mutation;
- -> for function result types;
- ==, !=, comparisons, arithmetic, and boolean operators for expressions.

The lexer must use longest-match tokenization for multi-character operators. Reserved words cannot be identifiers. Exact identifier Unicode policy and escape semantics remain subject to the lexical specification.

## 5. Core grammar (EBNF draft)

The grammar below defines syntax shape. It is not a substitute for semantic rules.

~~~ebnf
source          = "apolix", string, "{", program_body, "}" ;
program_body    = { top_level_item } ;
top_level_item  = function_decl | main_decl | binding_decl ;

main_decl       = "main", block ;
function_decl   = "fn", identifier, "(", [ parameters ], ")",
                  "->", type, block ;
parameters      = parameter, { ",", parameter } ;
parameter       = identifier, ":", type ;

binding_decl    = ( "let" | "var" ), identifier,
                  [ ":", type ], ":=", expression, ";" ;
assignment      = identifier, "<-", expression, ";" ;
simple_stmt     = binding_decl | assignment | output_stmt | return_stmt
                | expression_stmt ;
output_stmt     = "out", "(", expression, ")", ";" ;
return_stmt     = "return", [ expression ], ";" ;
expression_stmt = expression, ";" ;

block           = "{", { statement }, "}" ;
statement       = simple_stmt | when_stmt | loop_stmt | while_stmt | block ;
when_stmt       = "when", expression, block,
                  [ "else", block ] ;
loop_stmt       = "loop", expression, "times", block ;
while_stmt      = "while", expression, block ;

type            = "Text" | "Int" | "Real" | "Bool" | "Byte"
                | "Unit" | identifier ;
expression      = logical_or ;
~~~

The expression production is a named entry point. A complete grammar revision must expand it into precedence levels, calls, grouping, literals, and collection forms before parser implementation.

## 6. Semantic requirements

The compiler must reject, before execution:
- reading a name that is not in scope;
- duplicate declarations in the same scope;
- mutation of a let binding;
- a value whose type is incompatible with its declared or inferred type;
- non-boolean decision and while conditions;
- invalid function argument counts or types;
- a return value inconsistent with the function result type;
- a non-Unit function that can reach its end without returning.

Name resolution, type checking, and control-flow validation must operate on the same AST and produce source-located diagnostics.

## 7. Beginner experience without pseudocode

Beginner-friendly does not mean writing English sentences as code. It means:
- a small number of syntax rules;
- predictable punctuation and block boundaries;
- inference for straightforward local values;
- explicit types where they improve understanding or API stability;
- compiler messages that explain the mistake and point to its location;
- examples that compile and run exactly as documented.

Apolix must teach real programming constructs from the beginning, while introducing advanced concepts gradually.

## 8. Compatibility and migration

This proposal changes the current v0.1 surface syntax. Do not silently reinterpret existing source files. Before adoption:
1. approve the syntax and semantic decisions;
2. update the lexer token set;
3. redesign AST nodes to represent the new block and declaration forms;
4. implement the parser against the EBNF;
5. update semantic analysis;
6. add positive and negative conformance tests;
7. migrate examples and documentation;
8. only then mark the new syntax as implemented.

The old project/begin/finish/define/display syntax belongs to the separate legacy v0.1 parser API. It is compatibility-only and deprecated for new code; it is not the current CLI source syntax.

## 9. Originality standard

Apolix should not claim to be the world's first language to use any particular operator or keyword. A credible claim is narrower: Apolix is an independently designed language with its own specification, grammar, type rules, compiler, runtime, standard library, and developer workflow. Its distinctive value must be shown through working programs and measurable usability—not through unusual punctuation alone.
