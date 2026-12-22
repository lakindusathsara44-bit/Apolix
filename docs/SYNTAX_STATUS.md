# Apolix Syntax Status and Compatibility Policy

**Policy version:** 0.2-draft  
**Applies to:** source syntax and parser APIs in the current 0.x implementation.  
**Status:** adopted development policy; it does not freeze the 1.0 language.

This document distinguishes syntax that the current compiler accepts from syntax proposals and compatibility APIs. The implementation-aligned reference for accepted source forms is [Formal Grammar 0.2](FORMAL_GRAMMAR.md), with semantic and runtime constraints in [Core Language Baseline 0.2](CORE_LANGUAGE_BASELINE.md).

## 1. Status labels

- **Supported provisional:** implemented in the current compiler pipeline and covered by conformance tests, but may change before 1.0 under the compatibility rules below.
- **Candidate for 1.0:** a supported provisional form that the project intends to retain unless implementation experience or user feedback reveals a compelling reason to revise it. This is an intention, not a guarantee.
- **Compatibility-only / deprecated for new code:** retained for existing callers or old source compatibility, but new programs and examples should use the current core pipeline. No removal release is implied by this label.
- **Proposed / experimental:** design material or partial work that is not part of the supported source language. Do not use it in programs expected to compile with the current CLI.

## 2. Current syntax decisions

| Surface | Status | Decision |
|---|---|---|
| Full Syntax 0.2 (apolix "Name" { ... }) | Supported provisional; candidate for 1.0 | Primary explicit program form for multi-function programs and larger source files. |
| Dot Syntax 0.2 (.l, .v, .c/.e, .w, .r) | Supported provisional; candidate for 1.0 | Compact script form for short programs and progressive learning. It is an alternate spelling over the same core AST and semantic pipeline, not a separate language. |
| Shared core statements in Dot Syntax | Supported provisional | Dot programs may use the shared declarations, assignments, output, return, conditionals, and loops described in the formal grammar. |
| Legacy v0.1 parser and AST APIs | Compatibility-only; deprecated for new code | Kept separate from the current CLI pipeline. Do not use legacy syntax in new examples or documentation for ALS 0.2. No removal date is set. |
| docs/LANGUAGE_IDENTITY.md proposal | Historical design record | It records the design path. Where it conflicts with the current parser, grammar, or baseline, the current implementation-aligned documents take precedence. |
| Apolix Web DSL and other future extensions | Proposed / experimental | Design material only until parser, semantics, runtime/backend, tests, and docs exist. |

Neither Full Syntax nor Dot Syntax is declared permanently frozen in 0.2. Both remain eligible for refinement before the 1.0 compatibility policy is approved. The project will not silently remove either form during 0.x without updating the specification, examples, and migration notes.

## 3. Canonical guidance for new source

- Use Full Syntax for programs with functions, multiple logical sections, or when explicit program structure helps readability.
- Use Dot Syntax for compact scripts and beginner exercises where its concise commands improve readability.
- Do not mix the legacy v0.1 project / begin / finish / display surface into ALS 0.2 examples.
- Do not present proposed Web DSL syntax, collection syntax, modules, classes, or other unimplemented forms as compilable Apolix.

Both supported source forms compile through parse_core, semantic analysis, typed IR, bytecode lowering and verification, and the bytecode VM. Syntax recognition alone is not proof of semantic or runtime support.

## 4. Compatibility rules during 0.x

1. A change to supported syntax must update the formal grammar, core baseline, examples, and relevant conformance tests in the same change set.
2. Breaking changes must be called out in release notes or migration notes; they must not be disguised as cleanup.
3. Legacy compatibility APIs must remain isolated from the current CLI pipeline unless an explicit migration is designed and tested.
4. A proposed feature becomes supported only after implementation across all required compiler/runtime layers, positive and negative tests, and documentation.
5. No syntax is considered permanently stable until the 1.0 specification and semantic-versioning policy are approved.

## 5. Promotion and deprecation

A proposed feature may be promoted to supported provisional only when the repository quality gates pass. A supported provisional feature may become a 1.0 candidate after its semantics, diagnostics, compatibility impact, and conformance coverage have been reviewed. Deprecation of a supported feature requires a documented rationale and migration path; a removal requires a separately approved compatibility decision.

## 6. Authority and document precedence

For current compiler behavior, use these documents in this order:

1. [Formal Grammar 0.2](FORMAL_GRAMMAR.md) — lexical and syntactic structure.
2. [Core Language Baseline 0.2](CORE_LANGUAGE_BASELINE.md) — static semantics, runtime behavior, and limitations.
3. [Language Specification](LANGUAGE_SPEC.md) — project-wide ALS 0.2 overview.
4. [Core Syntax 0.2](CORE_SYNTAX.md) — explanatory examples and beginner-facing guidance.

The legacy [Language Identity and Core Syntax Proposal](LANGUAGE_IDENTITY.md) is historical context, not a competing normative specification.
