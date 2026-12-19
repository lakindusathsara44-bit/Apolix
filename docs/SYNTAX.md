# Apolix Syntax Notes

**Status:** provisional; not a frozen grammar. See [LEXICAL_SPEC.md](LEXICAL_SPEC.md) for the implemented lexer draft.

## Program shape

```apxl
project "ProgramName"

begin
    display "Hello"
finish
```

## Declarations

```apxl
define title as text = "Apolix"
define retries as integer = 3
change retries to retries + 1
```

## Conditional

```apxl
when retries > 0 then
    display "Retry available"
otherwise
    display "Finished"
endwhen
```

## Repetition

```apxl
repeat 3 times
    display "Apolix"
endrepeat
```

## Function

```apxl
function multiply(a as integer, b as integer) produces integer
    give a * b
endfunction
```

## Current lexical conventions

- Keywords are lowercase and case-sensitive.
- Identifiers use ASCII letters, digits, and underscores; they cannot start with a digit.
- Strings use double quotes. Supported escapes are `\\\"`, `\\\\`, `\\n`, `\\r`, `\\t`, and `\\0`.
- A `#` begins a line comment.
- Newlines are preserved as tokens for the parser.
- Operators currently recognized: `+ - * / % = == ! != < <= > >=`.
- Numeric literals support decimal integers and fractional decimals with optional digit separators.

The lexer recognizes tokens only. Operator precedence, expression grammar, statement termination, and block rules belong to the parser specification and remain to be finalized.
