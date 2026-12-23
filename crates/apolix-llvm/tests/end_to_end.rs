//! Compares native executables built from LLVM IR with the bytecode VM.
//! Requires `clang` on PATH; the tests are skipped with a note when it is absent.

use std::path::{Path, PathBuf};
use std::process::Command;

fn clang_available() -> bool {
    Command::new("clang").arg("--version").output().is_ok()
}

/// Builds `source` natively and returns (stdout, stderr, exit code).
fn run_native(name: &str, source: &str) -> (String, String, Option<i32>) {
    let dir = scratch_dir(name);
    let ir = apolix_llvm::emit(&apolix_compiler::lower_ir(source).expect("lowers"))
        .unwrap_or_else(|errors| panic!("emit failed: {errors:?}"));
    let ir_path = dir.join("program.ll");
    let exe_path = dir.join("program");
    std::fs::write(&ir_path, ir).expect("write IR");
    let build = Command::new("clang")
        .arg(&ir_path)
        .arg("-o")
        .arg(&exe_path)
        .output()
        .expect("run clang");
    assert!(
        build.status.success(),
        "clang failed: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(&exe_path).output().expect("run program");
    (
        String::from_utf8_lossy(&run.stdout).into_owned(),
        String::from_utf8_lossy(&run.stderr).into_owned(),
        run.status.code(),
    )
}

/// Runs `source` on the VM and returns its output.
fn run_vm(source: &str) -> Result<String, String> {
    let program = apolix_compiler::compile(source).expect("compiles");
    let mut output = Vec::new();
    apolix_vm::run(&program, &mut output).map_err(|error| error.message)?;
    Ok(String::from_utf8(output).expect("utf-8 output"))
}

/// The C runtime writes `\r\n` on Windows (text mode); the VM always writes `\n`.
fn normalize_newlines(text: &str) -> String {
    text.replace("\r\n", "\n")
}

fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("apolix-llvm-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create scratch directory");
    dir
}

fn assert_matches_vm(name: &str, source: &str) {
    if !clang_available() {
        eprintln!("skipping {name}: clang is not available");
        return;
    }
    let expected = run_vm(source).expect("VM run succeeds");
    let (stdout, stderr, code) = run_native(name, source);
    assert_eq!(code, Some(0), "native run failed: {stderr}");
    assert_eq!(
        normalize_newlines(&stdout),
        expected,
        "native output differs from VM"
    );
}

#[test]
fn examples_match_the_vm() {
    if !clang_available() {
        eprintln!("skipping examples: clang is not available");
        return;
    }
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    for entry in std::fs::read_dir(&examples).expect("examples directory") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("apxl") {
            continue;
        }
        let source = std::fs::read_to_string(&path).expect("read example");
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        assert_matches_vm(&name, &source);
    }
}

#[test]
fn integers_reals_and_text_match_the_vm() {
    assert_matches_vm(
        "numbers",
        r#"apolix "N" { main {
            out(7 / 2);
            out(-7 % 3);
            out(2 * 3 - 10);
            out(1.0 / 3.0);
            out(2 * 0.5);
            out(1.5 + 2);
            out(100.0);
            out(0.1 + 0.2);
            out(-2.25);
            out(3.0 < 4.5);
            out("a" + "b" + to_text(42));
            out("apple" < "banana");
            out(true and not false);
        } }"#,
    );
}

#[test]
fn loops_branches_and_recursion_match_the_vm() {
    assert_matches_vm(
        "control",
        r#"apolix "C" {
            fn fact(n: Int) -> Int {
                when n <= 1 { return 1; } else { return n * fact(n - 1); }
            }
            main {
                var n: Int := 3;
                loop 2 times { out(n); }
                while n > 0 { n <- n - 1; }
                out(fact(10));
                out(n);
            }
        }"#,
    );
}

#[test]
fn integer_overflow_is_a_runtime_error() {
    if !clang_available() {
        eprintln!("skipping overflow: clang is not available");
        return;
    }
    let source = r#"apolix "O" { main {
        var x: Int := 9223372036854775807;
        out(x + 1);
    } }"#;
    assert!(run_vm(source).unwrap_err().contains("integer overflow"));
    let (stdout, stderr, code) = run_native("overflow", source);
    assert_eq!(code, Some(1));
    assert!(stdout.is_empty());
    assert!(stderr.contains("integer overflow"), "stderr: {stderr}");
}

#[test]
fn division_by_zero_is_a_runtime_error() {
    if !clang_available() {
        eprintln!("skipping division: clang is not available");
        return;
    }
    let source = r#"apolix "D" { main {
        var d: Int := 0;
        out(10 / d);
    } }"#;
    assert!(run_vm(source).unwrap_err().contains("division by zero"));
    let (_, stderr, code) = run_native("division", source);
    assert_eq!(code, Some(1));
    assert!(stderr.contains("division by zero"), "stderr: {stderr}");
}
