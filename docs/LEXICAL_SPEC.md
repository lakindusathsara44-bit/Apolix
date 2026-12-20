# Apolix Lexical Specification

**Document:** ALS-LEX-001  
**Status:** implemented lexer behavior, documented as a 0.x draft; not a frozen 1.0 standard.

This document describes the lexical behavior implemented in `crates/apolix-lexer`. The lexer recognizes a broader token inventory than the current core parser supports. A recognized keyword or token does not by itself mean the corresponding language feature is implemented.

For the exact current language subset and grammar, see [Core Language Baseline 0.2](CORE_LANGUAGE_BASELINE.md). That baseline takes precedence where a broad lexer token list could be mistaken for supported syntax.
