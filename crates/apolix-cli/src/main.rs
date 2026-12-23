//! Apolix command-line entry point.
//!
//! - `apolix check <file>` parses and semantically checks a source file.
//! - `apolix run <file>` compiles a source file and executes it.
//! - `apolix emit-llvm <file>` prints the LLVM IR for a source file.
//! - `apolix build <file> -o <output>` builds a native executable with `clang`.

use apolix_compiler::Diagnostic;
use std::io::Write;
use std::process::ExitCode;

const USAGE: &str = "usage: apolix check <file.apxl>\n       apolix run <file.apxl>\n       apolix emit-llvm <file.apxl>\n       apolix build <file.apxl> -o <output>";

/// Wraps a writer and treats a closed pipe (BrokenPipe) as a normal end of output.
struct PipeTolerantWriter<W: std::io::Write> {
    inner: W,
    pipe_closed: bool,
}

impl<W: std::io::Write> std::io::Write for PipeTolerantWriter<W> {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        if self.pipe_closed {
            return Ok(buffer.len());
        }
        match self.inner.write(buffer) {
            Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => {
                self.pipe_closed = true;
                Ok(buffer.len())
            }
            other => other,
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        if self.pipe_closed {
            return Ok(());
        }
        match self.inner.flush() {
            Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => {
                self.pipe_closed = true;
                Ok(())
            }
            other => other,
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["check", path] => check_file(path),
        ["run", path] => run_file(path),
        ["emit-llvm", path] => emit_llvm_file(path),
        ["build", path, "-o", output] => build_file(path, output),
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
        Err(diagnostics) => report_diagnostics(path, &source, &diagnostics),
    }
}

fn run_file(path: &str) -> ExitCode {
    let source = match read_source(path) {
        Ok(source) => source,
        Err(code) => return code,
    };
    let program = match apolix_compiler::compile(&source) {
        Ok(program) => program,
        Err(diagnostics) => return report_diagnostics(path, &source, &diagnostics),
    };

    let stdout = std::io::stdout();
    let mut output = PipeTolerantWriter {
        inner: stdout.lock(),
        pipe_closed: false,
    };
    let result = apolix_vm::run(&program, &mut output);
    let flushed = output.flush();
    match (result, flushed) {
        (Ok(()), Ok(())) => ExitCode::SUCCESS,
        (Err(error), _) => {
            match error.span {
                Some(span) => {
                    eprintln!(
                        "{path}:{}:{}: runtime error: {}",
                        span.line, span.column, error.message
                    );
                    print_snippet(&source, span.line, span.column);
                }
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

/// Checks and lowers a source file to LLVM IR text, reporting any diagnostics.
fn generate_llvm(path: &str, source: &str) -> Result<String, ExitCode> {
    let ir = match apolix_compiler::lower_ir(source) {
        Ok(ir) => ir,
        Err(diagnostics) => return Err(report_diagnostics(path, source, &diagnostics)),
    };
    apolix_llvm::emit(&ir).map_err(|errors| {
        for error in &errors {
            eprintln!("{path}:{error}");
        }
        eprintln!("{} error(s) found", errors.len());
        ExitCode::FAILURE
    })
}

fn emit_llvm_file(path: &str) -> ExitCode {
    let source = match read_source(path) {
        Ok(source) => source,
        Err(code) => return code,
    };
    match generate_llvm(path, &source) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(code) => code,
    }
}

fn build_file(path: &str, output: &str) -> ExitCode {
    let source = match read_source(path) {
        Ok(source) => source,
        Err(code) => return code,
    };
    let text = match generate_llvm(path, &source) {
        Ok(text) => text,
        Err(code) => return code,
    };
    let ir_path = format!("{output}.ll");
    if let Err(error) = std::fs::write(&ir_path, text) {
        eprintln!("error: cannot write '{ir_path}': {error}");
        return ExitCode::from(2);
    }
    match std::process::Command::new("clang")
        .arg("-Wno-override-module")
        .arg(&ir_path)
        .arg("-o")
        .arg(output)
        .status()
    {
        Ok(status) if status.success() => {
            println!("{output}: built (LLVM IR kept at {ir_path})");
            ExitCode::SUCCESS
        }
        Ok(_) => {
            eprintln!("error: clang failed to build '{ir_path}'");
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("error: cannot run clang (install LLVM/clang to build executables): {error}");
            ExitCode::FAILURE
        }
    }
}

fn report_diagnostics(path: &str, source: &str, diagnostics: &[Diagnostic]) -> ExitCode {
    for diagnostic in diagnostics {
        eprintln!("{path}:{diagnostic}");
        print_snippet(source, diagnostic.line, diagnostic.column);
    }
    eprintln!("{} error(s) found", diagnostics.len());
    ExitCode::FAILURE
}

/// Returns the source line at `line` (1-based) and a marker line whose caret sits under `column` (1-based).
/// Tabs before the caret are kept so the caret aligns in terminals. Returns None if the position is out of range.
fn snippet_lines(source: &str, line: usize, column: usize) -> Option<(String, String)> {
    let text = source.lines().nth(line.checked_sub(1)?)?;
    if column == 0 || column > text.chars().count() + 1 {
        return None;
    }
    let mut marker = String::new();
    let mut count = 0;
    for character in text.chars() {
        if count + 1 >= column {
            break;
        }
        marker.push(if character == '\t' { '\t' } else { ' ' });
        count += 1;
    }
    while count + 1 < column {
        marker.push(' ');
        count += 1;
    }
    marker.push('^');
    Some((text.to_owned(), marker))
}

/// Prints the snippet for a position to stderr, indented by four spaces. Prints nothing if the position is out of range.
fn print_snippet(source: &str, line: usize, column: usize) {
    if let Some((text, marker)) = snippet_lines(source, line, column) {
        eprintln!("    {text}");
        eprintln!("    {marker}");
    }
}

#[cfg(test)]
mod tests {
    use super::{PipeTolerantWriter, snippet_lines};
    use apolix_compiler::check;
    use std::io::{self, Write};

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

    #[test]
    fn snippet_lines_preserves_tabs_before_the_caret() {
        assert_eq!(
            snippet_lines("\tname", 1, 2),
            Some(("\tname".to_owned(), "\t^".to_owned()))
        );
    }

    #[test]
    fn snippet_lines_returns_none_for_out_of_range_positions() {
        assert_eq!(snippet_lines("one", 0, 1), None);
        assert_eq!(snippet_lines("one", 2, 1), None);
        assert_eq!(snippet_lines("one", 1, 0), None);
        assert_eq!(snippet_lines("one", 1, 5), None);
    }

    struct BrokenPipe;

    impl Write for BrokenPipe {
        fn write(&mut self, _buffer: &[u8]) -> io::Result<usize> {
            Err(io::ErrorKind::BrokenPipe.into())
        }

        fn flush(&mut self) -> io::Result<()> {
            Err(io::ErrorKind::BrokenPipe.into())
        }
    }

    #[test]
    fn pipe_tolerant_writer_treats_broken_pipe_as_success() {
        let mut writer = PipeTolerantWriter {
            inner: BrokenPipe,
            pipe_closed: false,
        };
        assert_eq!(writer.write(b"output").unwrap(), 6);
        assert!(writer.flush().is_ok());
        assert_eq!(writer.write(b"more").unwrap(), 4);
    }
}
