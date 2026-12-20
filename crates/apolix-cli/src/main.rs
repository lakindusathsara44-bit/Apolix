//! Apolix command-line entry point.
//!
//! - `apolix check <file>` parses and semantically checks a source file.
//! - `apolix run <file>` compiles a source file and executes it.

use apolix_compiler::Diagnostic;
use std::io::Write;
use std::process::ExitCode;

const USAGE: &str = "usage: apolix check <file.apxl>\n       apolix run <file.apxl>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["check", path] => check_file(path),
        ["run", path] => run_file(path),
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

fn read_source(path: &str) -> Result<String, ExitCode> {
    std::fs::read_to_string(path).map_err(|error| {
        eprintln!("error: cannot read '{path}': {error}");
        ExitCode::from(2)
    })
}

fn check_file(path: &str) -> ExitCode {
    let source = match read_source(path) {
        Ok(source) => source,
        Err(code) => return code,
    };
    match apolix_compiler::check(&source) {
        Ok(()) => {
            println!("{path}: ok");
            ExitCode::SUCCESS
        }
        Err(diagnostics) => report_diagnostics(path, &diagnostics),
    }
}

fn run_file(path: &str) -> ExitCode {
    let source = match read_source(path) {
        Ok(source) => source,
        Err(code) => return code,
    };
    let program = match apolix_compiler::compile(&source) {
        Ok(program) => program,
        Err(diagnostics) => return report_diagnostics(path, &diagnostics),
    };

    let stdout = std::io::stdout();
    let mut output = stdout.lock();
    let result = apolix_vm::run(&program, &mut output);
    let flushed = output.flush();
    match (result, flushed) {
        (Ok(()), Ok(())) => ExitCode::SUCCESS,
        (Err(error), _) => {
            match error.span {
                Some(span) => eprintln!(
                    "{path}:{}:{}: runtime error: {}",
                    span.line, span.column, error.message
                ),
                None => eprintln!("{path}: runtime error: {}", error.message),
            }
            ExitCode::FAILURE
        }
        (Ok(()), Err(error)) => {
            eprintln!("{path}: failed to write output: {error}");
            ExitCode::FAILURE
        }
    }
}

fn report_diagnostics(path: &str, diagnostics: &[Diagnostic]) -> ExitCode {
    for diagnostic in diagnostics {
        eprintln!("{path}:{diagnostic}");
    }
    eprintln!("{} error(s) found", diagnostics.len());
    ExitCode::FAILURE
}

#[cfg(test)]
mod tests {
    use apolix_compiler::check;

    #[test]
    fn valid_program_checks_clean() {
        assert!(check(".l \"ok\"").is_ok());
    }

    #[test]
    fn invalid_program_reports_position_in_display_format() {
        let diagnostics = check(".l missing").unwrap_err();
        assert_eq!(
            diagnostics[0].to_string(),
            "1:4: error: undefined variable 'missing'"
        );
    }
}
