# Apolix Learning and Language Design Principles

**Status:** normative design direction for future language work. This document does not claim that planned features are already implemented.

## Product promise

Apolix aims to be **easy to learn, easy to read, and powerful to build with**. A learner with basic computer literacy should be able to write a useful first program before needing to understand advanced programming concepts.

The goal is not to remove programming concepts or hide every detail. The goal is to introduce complexity progressively, keep common tasks concise, and make advanced control available when needed.

## Who Apolix is for

- First-time programmers learning variables, decisions, loops, and functions.
- Students who need readable examples and actionable diagnostics.
- Independent developers building scripts, applications, games, tools, and websites.
- Experienced developers who need static guarantees, predictable performance, and low-level control when appropriate.

## Core principles

### 1. Progressive disclosure

Teach a small, consistent core first. Advanced features such as generics, concurrency, memory control, and metaprogramming should be discoverable later without making beginner programs harder to read.

### 2. Readable, consistent syntax

Prefer a small number of regular language constructs. Use clear block boundaries, consistent naming, and predictable punctuation. Avoid adding multiple syntactic forms for the same common operation unless there is a compelling usability or interoperability reason.

### 3. Helpful defaults, explicit escape hatches

Infer types when the compiler can do so reliably. Require explicit annotations where inference would be ambiguous or make public APIs difficult to understand. Offer advanced control without making it mandatory for beginners.

### 4. Errors that teach

Diagnostics should identify the source location, explain the actual problem in plain language, and suggest a safe correction where possible. Avoid cryptic compiler messages and cascading noise.

### 5. Safe by default

Prefer immutable bindings when mutation is unnecessary, check types before execution, make resource ownership understandable, and keep unsafe or privileged operations explicit. Safety rules must be specified precisely rather than promised vaguely.

### 6. Useful from the first lesson

The standard library and tooling should make simple tasks practical: text input/output, strings, numbers, collections, files, JSON, and testing. Beginner examples should run with minimal setup.

### 7. One language, multiple domains

Apolix should remain a general-purpose language. Domain profiles such as Apolix Web should reuse the core type system, diagnostics, tooling, and module conventions rather than becoming unrelated mini-languages.

## Beginner-to-expert learning path

1. **Start:** display text, values, variables, and simple expressions.
2. **Think:** conditions, loops, collections, and functions.
3. **Build:** modules, files, JSON, packages, and tests.
4. **Create:** web interfaces, games, and application projects through supported libraries or domain profiles.
5. **Master:** types, generics, pattern matching, concurrency, performance, and systems capabilities.

Each stage should have a runnable tutorial, small exercises, expected output, and common-error explanations.

## Design quality gates

A proposed feature should be reviewed against these questions:

- Can a beginner understand its basic example without first learning several unrelated concepts?
- Is there one obvious, consistent way to perform the common task?
- Does the compiler produce a useful error for likely mistakes?
- Does the feature compose with existing types, functions, modules, and tooling?
- Can its behavior be specified and tested precisely?
- Does it add real capability without making everyday code harder to read?

If a feature fails these checks, simplify or defer it.

## Example direction (illustrative only)

The following is a design sketch, not guaranteed valid syntax in the current compiler:

```apxl
project "FirstProgram"
begin
    define name as text = "Apolix"
    display "Hello, " + name
finish
```

The first lesson should explain every line. Later lessons can introduce types, functions, collections, and larger program structure.

## What "unique" should mean

Apolix should not claim that readable syntax, type inference, garbage collection, or web generation are individually unprecedented. These ideas exist in other languages and tools.

Its distinctiveness should come from a coherent combination: a gentle learning path, consistent human-readable syntax, strong static analysis, helpful diagnostics, a practical standard library, and a unified workflow across general-purpose and domain-specific development.

Uniqueness must be demonstrated through the language specification, implementation, tests, and real projects—not marketing claims.

## Non-goals

- Do not make syntax resemble unrestricted natural language; ambiguity makes parsing and maintenance harder.
- Do not sacrifice type safety or predictable behavior merely to save keystrokes.
- Do not promise that one short program can replace every specialist tool.
- Do not add features to imitate another language's checklist.
- Do not describe proposed features as implemented until code, tests, and documentation confirm them.

## Acceptance criteria for beginner friendliness

Before a stable release, Apolix should provide:

- A first-program tutorial that a new learner can complete independently.
- A beginner guide for variables, conditions, loops, and functions.
- Clear diagnostics with source locations and correction guidance.
- Consistent formatting and a formatter.
- A standard library reference with runnable examples.
- A test suite covering documented examples.
- A compatibility and versioning policy.
