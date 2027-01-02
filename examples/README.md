# Apolix Examples

These examples use the currently implemented Apolix 0.2 syntax. They are intended to be run with the repository's CLI from the repository root.

## Run an example

```sh
cargo run -p apolix-cli -- run examples/print.apxl
cargo run -p apolix-cli -- run examples/loops.apxl
cargo run -p apolix-cli -- run examples/calculator.apxl
```

If the CLI is installed, use `apolix run <file.apxl>` instead.

## Examples

- `hello.apxl` — Full Syntax hello-world program.
- `hello_dot.apxl` — minimal Dot Syntax output.
- `print.apxl` — output strings, numbers, booleans, and combined text.
- `counter.apxl` — mutable variables, a while loop, and a conditional.
- `loops.apxl` — counted repeat and while loops.
- `calculator.apxl` — typed functions for addition, subtraction, multiplication, and division using fixed sample values.
- `fibonacci.apxl` — recursive functions.
- `grades.apxl` — functions, nested conditionals, and text results.

## Calculator note

The calculator demonstrates arithmetic functions with sample values; it does not read interactive keyboard input. Standard input is not currently part of the implemented Apolix runtime.
