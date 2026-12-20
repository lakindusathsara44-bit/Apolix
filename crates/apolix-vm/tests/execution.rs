//! End-to-end execution tests: source text -> bytecode -> VM output.

use apolix_compiler::compile;
use apolix_vm::{RuntimeError, run};

fn execute(source: &str) -> Result<String, RuntimeError> {
    let program = compile(source).unwrap_or_else(|diagnostics| {
        panic!("program should compile, got {diagnostics:?}\n{source}")
    });
    let mut output = Vec::new();
    run(&program, &mut output)?;
    Ok(String::from_utf8(output).expect("output is UTF-8"))
}

fn output_of(source: &str) -> String {
    execute(source).unwrap_or_else(|error| panic!("program should run, got {error}\n{source}"))
}

fn runtime_error_of(source: &str) -> RuntimeError {
    match execute(source) {
        Ok(output) => panic!("expected a runtime error, got output {output:?}"),
        Err(error) => error,
    }
}

#[test]
fn dot_hello_world() {
    assert_eq!(output_of(".l \"Hello world\""), "Hello world\n");
}

#[test]
fn full_syntax_sample_program() {
    let source = r#"apolix "FirstProgram" {
    fn add(left: Int, right: Int) -> Int {
        return left + right;
    }

    main {
        let name: Text := "Apolix";
        var total: Int := add(12, 8);

        total <- total + 1;
        out("Hello, " + name);

        when total >= 20 {
            out("Passed");
        } else {
            out("Try again");
        }
    }
}"#;
    assert_eq!(output_of(source), "Hello, Apolix\nPassed\n");
}

#[test]
fn dot_while_and_conditional() {
    let source = ".v score = 0\n\n.w score < 3 {\n    .l score\n    score <- score + 1\n}\n\n.c score == 3 {\n    .l \"Completed!\"\n}\n.e {\n    .l \"Not completed\"\n}\n";
    assert_eq!(output_of(source), "0\n1\n2\nCompleted!\n");
}

#[test]
fn recursion_computes_fibonacci() {
    let source = r#"apolix "Fib" {
    fn fib(n: Int) -> Int {
        when n <= 1 {
            return n;
        } else {
            return fib(n - 1) + fib(n - 2);
        }
    }
    main {
        out(fib(10));
        out(fib(20));
    }
}"#;
    assert_eq!(output_of(source), "55\n6765\n");
}

#[test]
fn loops_run_the_expected_number_of_times() {
    let source = r#"apolix "Loops" {
    main {
        var n: Int := 3;
        loop 2 times {
            out("counted");
        }
        while n > 0 {
            out(n);
            n <- n - 1;
        }
        loop 0 times {
            out("never");
        }
    }
}"#;
    assert_eq!(output_of(source), "counted\ncounted\n3\n2\n1\n");
}

#[test]
fn mixed_int_and_real_arithmetic_promotes_to_real() {
    let source =
        "apolix \"Mix\" { main { out(2.0 * 3); out(1.5 + 1); out(7 / 2); out(1_000.5); } }";
    assert_eq!(output_of(source), "6.0\n2.5\n3\n1000.5\n");
}

#[test]
fn bool_and_text_operations() {
    let source = r#"apolix "Ops" {
    main {
        out(true and not false);
        out("apple" < "banana");
        out("ab" + "cd" == "abcd");
    }
}"#;
    assert_eq!(output_of(source), "true\ntrue\ntrue\n");
}

#[test]
fn integer_division_truncates_toward_zero() {
    let source = "apolix \"Div\" { main { out(7 / 2); out(-7 / 2); out(-7 % 3); } }";
    assert_eq!(output_of(source), "3\n-3\n-1\n");
}

#[test]
fn integer_overflow_is_a_runtime_error() {
    let error = runtime_error_of(
        "apolix \"Overflow\" {\n    main {\n        out(9223372036854775807 + 1);\n    }\n}",
    );
    assert_eq!(error.message, "integer overflow");
    assert_eq!(error.span.map(|s| s.line), Some(3));
}

#[test]
fn division_by_zero_is_a_runtime_error() {
    let error = runtime_error_of("apolix \"Zero\" { main { var d: Int := 0; out(10 / d); } }");
    assert_eq!(error.message, "division by zero");
}

#[test]
fn unbounded_recursion_reports_stack_overflow() {
    let error = runtime_error_of(
        "apolix \"Deep\" {\n    fn forever(n: Int) -> Int {\n        return forever(n + 1);\n    }\n    main {\n        out(forever(0));\n    }\n}",
    );
    assert!(error.message.starts_with("call stack overflow"), "{error}");
}

#[test]
fn nested_branches_select_exactly_one_path() {
    let source = r#"apolix "Branch" {
    fn sign(n: Int) -> Text {
        when n < 0 {
            return "negative";
        } else {
            when n == 0 {
                return "zero";
            } else {
                return "positive";
            }
        }
    }
    main {
        out(sign(-4));
        out(sign(0));
        out(sign(9));
    }
}"#;
    assert_eq!(output_of(source), "negative\nzero\npositive\n");
}

#[test]
fn vm_rejects_invalid_bytecode_before_execution() {
    let mut program = compile(".l \"should not run\"").expect("program compiles");
    program.main.entry = apolix_ir::BlockId(u32::MAX);
    let mut output = Vec::new();
    let error = run(&program, &mut output).expect_err("invalid bytecode is rejected");
    assert!(error.message.starts_with("invalid bytecode"));
    assert!(output.is_empty());
}

#[test]
fn function_calls_can_be_statements() {
    let source = r#"apolix "Calls" {
        fn greet(name: Text) -> Unit {
            out("Hello, " + name);
            return;
        }
        fn double(n: Int) -> Int { return n * 2; }
        main {
            greet("Apolix");
            out(double(4));
            double(5);
        }
    }"#;
    assert_eq!(output_of(source), "Hello, Apolix\n8\n");
}

#[test]
fn to_text_converts_all_supported_scalar_values() {
    let source = r#"apolix "TextConversion" {
        main {
            out(to_text(42));
            out(to_text(2.5));
            out(to_text(3.0));
            out(to_text(true));
            out(to_text("same"));
        }
    }"#;
    assert_eq!(output_of(source), "42\n2.5\n3.0\ntrue\nsame\n");
}

#[test]
fn to_text_rejects_wrong_argument_count() {
    let errors = apolix_compiler::compile("apolix \"Bad\" { main { out(to_text(1, 2)); } }")
        .expect_err("to_text accepts exactly one argument");
    assert!(
        errors
            .iter()
            .any(|error| error.message.contains("expects 1"))
    );
}
