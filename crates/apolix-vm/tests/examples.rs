//! Keeps the sample programs in `examples/` working: each file must
//! compile, run, and produce the output recorded here. A new example file must
//! also be added to the expectations table, so it can never be left untested.

use apolix_compiler::compile;
use apolix_vm::run;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

fn examples_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

fn expected_outputs() -> BTreeMap<&'static str, &'static str> {
    BTreeMap::from([
        ("counter.apxl", "0\n1\n2\nCompleted!\n"),
        ("fibonacci.apxl", "55\n6765\n"),
        (
            "grades.apxl",
            "Score 95 -> A (bonus)\nScore 72 -> C (no bonus)\nScore 40 -> F (no bonus)\nfib(10) is 55\n",
        ),
        ("hello.apxl", "Hello from Apolix!\n"),
        ("hello_dot.apxl", "Hello world\n"),
    ])
}

#[test]
fn every_example_compiles_and_prints_its_expected_output() {
    let expectations = expected_outputs();
    let mut found = Vec::new();

    for entry in fs::read_dir(examples_dir()).expect("examples directory exists") {
        let path = entry.expect("readable directory entry").path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("apxl") {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .expect("UTF-8 file name")
            .to_string();
        found.push(name.clone());

        let expected = expectations
            .get(name.as_str())
            .unwrap_or_else(|| panic!("no expected output recorded for examples/{name}"));
        let source = fs::read_to_string(&path).expect("example is readable");
        let program = compile(&source).unwrap_or_else(|diagnostics| {
            panic!("examples/{name} failed to compile: {diagnostics:?}")
        });

        let mut output = Vec::new();
        run(&program, &mut output)
            .unwrap_or_else(|error| panic!("examples/{name} failed at runtime: {error}"));
        let output = String::from_utf8(output).expect("output is UTF-8");

        assert_eq!(output, *expected, "unexpected output from examples/{name}");
    }

    for name in expectations.keys() {
        assert!(
            found.iter().any(|found_name| found_name == name),
            "expectation for examples/{name} has no matching file"
        );
    }
}
