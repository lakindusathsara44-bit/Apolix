//! Apolix command-line entry point.
//!
//! `apolix check <file>` parses and semantically checks a source file and
//! reports diagnostics. Program execution is not implemented yet.

use apolix_parser::CoreParserError;
use std::process::ExitCode;

const USAGE: &str = "usage: apolix check <file.apxl>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["check", path] => check_file(path),
        ["--version" | "-V"] => {
            println!("apolix {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        ["--help" | "-h" | "help"] => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn check_file(path: &str) -> ExitCode {
    let source = match std::fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("error: cannot read '{path}': {error}");
            return ExitCode::from(2);
        }
    };

    let diagnostics = check_source(&source);
    if diagnostics.is_empty() {
        println!("{path}: ok");
        return ExitCode::SUCCESS;
    }
    for diagnostic in &diagnostics {
        eprintln!("{path}:{diagnostic}");
    }
    eprintln!("{} error(s) found", diagnostics.len());
    ExitCode::FAILURE
}

fn check_source(source: &str) -> Vec<String> {
    let program = match apolix_parser::parse_core(source) {
        Ok(program) => program,
        Err(CoreParserError::Lexical(errors)) => {
            return errors
                .iter()
                .map(|e| format_diagnostic(e.span.line, e.span.column, &e.message))
                .collect();
        }
        Err(CoreParserError::Syntax(errors)) => {
            return errors
                .iter()
                .map(|e| format_diagnostic(e.span.line, e.span.column, &e.message))
                .collect();
        }
    };

    match apolix_semantics::analyze_core(&program) {
        Ok(_) => Vec::new(),
        Err(errors) => errors
            .iter()
            .map(|e| format_diagnostic(e.span.line, e.span.column, &e.message))
            .collect(),
    }
}

fn format_diagnostic(line: usize, column: usize, message: &str) -> String {
    format!("{line}:{column}: error: {message}")
}

#[cfg(test)]
mod tests {
    use super::check_source;

    const FULL_PROGRAM: &str = r#"apolix "FirstProgram" {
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

    #[test]
    fn dot_syntax_program_passes() {
        assert!(check_source(".l \"Hello world\"").is_empty());
    }

    #[test]
    fn full_syntax_program_passes() {
        assert!(check_source(FULL_PROGRAM).is_empty());
    }

    #[test]
    fn undefined_name_is_reported_with_position() {
        let diagnostics = check_source(".l missing");
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].starts_with("1:"), "{diagnostics:?}");
        assert!(diagnostics[0].contains(": error: "), "{diagnostics:?}");
    }

    #[test]
    fn syntax_error_is_reported() {
        assert!(!check_source(r#"apolix "P" { main { out(1 +); } }"#).is_empty());
    }

    #[test]
    fn lexical_error_is_reported() {
        assert!(!check_source(r#"apolix "P" { main { out(1 @ 2); } }"#).is_empty());
    }
}
