//! Resource limits: custom limits are enforced, and the defaults keep their values.

use apolix_compiler::compile;
use apolix_vm::{Limits, MAX_CALL_DEPTH, MAX_EXECUTION_STEPS, run, run_with_limits};

const LOOPING: &str = r#"apolix "Loop" {
    main { var i: Int := 0; loop 50 times { i <- i + 1; } out(i); }
}"#;

const RECURSIVE: &str = r#"apolix "Deep" {
    main { out(down(30)); }
    fn down(n: Int) -> Int {
        when n == 0 { return 0; }
        return down(n - 1) + 1;
    }
}"#;

#[test]
fn defaults_match_the_published_constants() {
    let limits = Limits::default();
    assert_eq!(limits.max_call_depth, MAX_CALL_DEPTH);
    assert_eq!(limits.max_execution_steps, MAX_EXECUTION_STEPS);
}

#[test]
fn default_run_is_unchanged_for_ordinary_programs() {
    let program = compile(LOOPING).expect("compiles");
    let mut out = Vec::new();
    run(&program, &mut out).expect("runs");
    assert_eq!(String::from_utf8(out).unwrap(), "50\n");
}

#[test]
fn step_limit_stops_a_run_with_a_runtime_error() {
    let program = compile(LOOPING).expect("compiles");
    let limits = Limits {
        max_execution_steps: 20,
        ..Limits::default()
    };
    let error = run_with_limits(&program, &mut Vec::new(), &limits)
        .expect_err("the step limit must stop the run");
    assert!(error.message.contains("execution step limit exceeded (20)"));
}

#[test]
fn call_depth_limit_stops_a_run_with_a_runtime_error() {
    let program = compile(RECURSIVE).expect("compiles");
    let limits = Limits {
        max_call_depth: 10,
        ..Limits::default()
    };
    let error = run_with_limits(&program, &mut Vec::new(), &limits)
        .expect_err("the call depth limit must stop the run");
    assert!(error.message.contains("more than 10 nested calls"));
}

#[test]
fn generous_custom_limits_allow_the_same_programs() {
    let program = compile(RECURSIVE).expect("compiles");
    let mut out = Vec::new();
    run_with_limits(&program, &mut out, &Limits::default()).expect("runs");
    assert_eq!(String::from_utf8(out).unwrap(), "30\n");
}
