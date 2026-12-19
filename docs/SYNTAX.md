# Apolix Syntax Notes

**Status:** provisional; not a frozen grammar.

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

Keyword casing, comments, whitespace, operator precedence, string escaping, and block termination must be defined in the formal grammar before implementation is considered stable.
