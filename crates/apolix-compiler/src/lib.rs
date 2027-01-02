//! Compiler orchestration for Apolix.
//!
//! Connects the frontend (parse and semantic analysis), IR lowering, and
//! bytecode lowering into two entry points: [`check`] stops after semantic
//! analysis, and [`compile`] produces verified bytecode ready for `apolix-vm`.

use apolix_bytecode::BytecodeProgram;
use apolix_parser::{CoreParserError, parse_core};
use apolix_semantics::{SemanticError, analyze_core};
use std::fmt;

/// A compile-time problem with a source position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: error: {}", self.line, self.column, self.message)
    }
}

/// Parse and semantically check `source` without producing code.
pub fn check(source: &str) -> Result<(), Vec<Diagnostic>> {
    let program = parse_core(source).map_err(parse_diagnostics)?;
    analyze_core(&program)
        .map(|_| ())
        .map_err(semantic_diagnostics)
}

/// Parse, check, lower to IR and bytecode, and verify the result.
pub fn compile(source: &str) -> Result<BytecodeProgram, Vec<Diagnostic>> {
    let program = parse_core(source).map_err(parse_diagnostics)?;
    let semantic = analyze_core(&program).map_err(semantic_diagnostics)?;
    let ir = apolix_ir::lower(&program, &semantic).map_err(|errors| {
        errors
            .into_iter()
            .map(|e| Diagnostic {
                line: e.span.line,
                column: e.span.column,
                message: e.message,
            })
            .collect::<Vec<_>>()
    })?;
    apolix_bytecode::lower(&ir).map_err(|errors| {
        errors
            .into_iter()
            .map(|e| Diagnostic {
                line: e.span.line,
                column: e.span.column,
                message: e.message,
            })
            .collect()
    })
}

fn parse_diagnostics(error: CoreParserError) -> Vec<Diagnostic> {
    match error {
        CoreParserError::Lexical(errors) => errors
            .into_iter()
            .map(|e| Diagnostic {
                line: e.span.line,
                column: e.span.column,
                message: e.message,
            })
            .collect(),
        CoreParserError::Syntax(errors) => errors
            .into_iter()
            .map(|e| Diagnostic {
                line: e.span.line,
                column: e.span.column,
                message: e.message,
            })
            .collect(),
    }
}

fn semantic_diagnostics(errors: Vec<SemanticError>) -> Vec<Diagnostic> {
    errors
        .into_iter()
        .map(|e| Diagnostic {
            line: e.span.line,
            column: e.span.column,
            message: e.message,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{check, compile};
    use std::fs;
    use std::path::Path;

    #[test]
    fn every_example_program_compiles() {
        let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        let mut checked = 0;
        for entry in fs::read_dir(&examples).expect("examples directory exists") {
            let path = entry.expect("readable directory entry").path();
            if path.extension().and_then(|e| e.to_str()) != Some("apxl") {
                continue;
            }
            let source = fs::read_to_string(&path).expect("example is readable");
            if let Err(diagnostics) = compile(&source) {
                panic!("{} failed to compile: {diagnostics:?}", path.display());
            }
            checked += 1;
        }
        assert!(checked > 0, "no examples found");
    }

    #[test]
    fn check_reports_semantic_errors_with_positions() {
        let diagnostics = check(".l missing").unwrap_err();
        assert_eq!(diagnostics.len(), 1);
        assert_eq!((diagnostics[0].line, diagnostics[0].column), (1, 4));
    }
    #[test]
    fn check_and_compile_reject_the_same_als_0_2_1_invalid_programs() {
        let huge_integer =
            r#"apolix "IntegerRange" { main { let value := 9223372036854775808; } }"#;
        let huge_real = format!(
            "apolix \"RealRange\" {{ main {{ let value := {}.0; }} }}",
            "9".repeat(400)
        );
        let unit_parameter =
            r#"apolix "UnitParameter" { fn invalid(value: Unit) -> Unit { return; } main {} }"#;
        let unit_variable = r#"apolix "UnitVariable" { fn nothing() -> Unit { return; } main { let value := nothing(); } }"#;

        for source in [
            huge_integer,
            huge_real.as_str(),
            unit_parameter,
            unit_variable,
        ] {
            let checked = check(source).expect_err("check must reject invalid source");
            let compiled = compile(source).expect_err("compile must reject invalid source");
            assert_eq!(
                checked, compiled,
                "check/compile diagnostics differ for {source}"
            );
        }
    }
}

