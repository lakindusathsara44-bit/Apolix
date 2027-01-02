//! Semantic analysis for the Apolix 0.2 core AST.
use crate::SemanticError;
use apolix_ast::{
    CoreBinaryOperator as B, CoreExpression as E, CoreFunction, CoreProgram, CoreStatement as S,
    CoreTypeName as T, CoreUnaryOperator as U,
};
use apolix_lexer::Span;
use std::collections::HashMap;

/// A function signature available to calls in the analyzed core program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreFunctionSignature {
    pub parameters: Vec<T>,
    pub return_type: T,
}

/// Semantic information produced for a 0.2 core program.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CoreSemanticModel {
    pub functions: HashMap<String, CoreFunctionSignature>,
    pub main_variables: HashMap<String, T>,
}

/// Analyze either a full-syntax or Dot-Syntax program after parsing it with
/// `apolix_parser::parse_core`.
/// Name of the built-in conversion function `to_text(value) -> Text`.
pub const BUILTIN_TO_TEXT: &str = "to_text";

pub fn analyze_core(program: &CoreProgram) -> Result<CoreSemanticModel, Vec<SemanticError>> {
    CoreAnalyzer::new().run(program)
}

#[derive(Clone)]
struct Variable {
    ty: T,
    mutable: bool,
}

struct CoreAnalyzer {
    scopes: Vec<HashMap<String, Variable>>,
    functions: HashMap<String, CoreFunctionSignature>,
    errors: Vec<SemanticError>,
    return_type: Option<T>,
}

impl CoreAnalyzer {
    fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
            functions: HashMap::new(),
            errors: Vec::new(),
            return_type: None,
        }
    }

    fn run(mut self, program: &CoreProgram) -> Result<CoreSemanticModel, Vec<SemanticError>> {
        // Register every signature first, so forward calls are supported.
        for function in &program.functions {
            if function.name == BUILTIN_TO_TEXT {
                self.error(
                    function.span,
                    format!("'{BUILTIN_TO_TEXT}' is a built-in function and cannot be redefined"),
                );
                continue;
            }
            if self.functions.contains_key(&function.name) {
                self.error(
                    function.span,
                    format!("function '{}' is already declared", function.name),
                );
                continue;
            }
            self.functions.insert(
                function.name.clone(),
                CoreFunctionSignature {
                    parameters: function.parameters.iter().map(|p| p.ty.clone()).collect(),
                    return_type: function.return_type.clone(),
                },
            );
        }

        for function in &program.functions {
            self.function(function);
        }

        self.scopes = vec![HashMap::new()];
        self.return_type = None;
        for statement in &program.main {
            self.statement(statement);
        }

        let main_variables = self.scopes[0]
            .iter()
            .map(|(name, variable)| (name.clone(), variable.ty.clone()))
            .collect();

        if self.errors.is_empty() {
            Ok(CoreSemanticModel {
                functions: self.functions,
                main_variables,
            })
        } else {
            Err(self.errors)
        }
    }

    fn error(&mut self, span: Span, message: impl Into<String>) {
        self.errors.push(SemanticError {
            message: message.into(),
            span,
        });
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        if self.scopes.len() > 1 {
            self.scopes.pop();
        }
    }

    fn declare(&mut self, name: &str, ty: T, span: Span, mutable: bool) {
        let already_declared = self
            .scopes
            .last()
            .is_some_and(|scope| scope.contains_key(name));
        if already_declared {
            self.error(span, format!("'{name}' is already declared in this scope"));
        } else if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_owned(), Variable { ty, mutable });
        }
    }

    fn lookup(&self, name: &str) -> Option<&Variable> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name))
    }

    fn function(&mut self, function: &CoreFunction) {
        self.push_scope();
        let previous = self.return_type.replace(function.return_type.clone());
        self.validate_type(&function.return_type, function.span);
        for parameter in &function.parameters {
            self.validate_type(&parameter.ty, parameter.span);
            self.validate_value_type(&parameter.ty, parameter.span, "parameter", &parameter.name);
            // Parameters are immutable in the initial core language.
            self.declare(&parameter.name, parameter.ty.clone(), parameter.span, false);
        }
        for statement in &function.body {
            self.statement(statement);
        }
        if function.return_type != T::Unit && !block_returns(&function.body) {
            self.error(
                function.span,
                format!(
                    "function '{}' may finish without returning a value",
                    function.name
                ),
            );
        }
        self.return_type = previous;
        self.pop_scope();
    }

    fn statement(&mut self, statement: &S) {
        match statement {
            S::Let {
                name,
                ty,
                value,
                span,
            }
            | S::Var {
                name,
                ty,
                value,
                span,
            } => {
                let mutable = matches!(statement, S::Var { .. });
                let inferred = self.expression(value);
                let declared = ty.clone().or(inferred.clone());
                match declared {
                    Some(actual_type) => {
                        self.validate_type(&actual_type, *span);
                        self.validate_value_type(&actual_type, *span, "variable", name);
                        if let (Some(expected), Some(actual)) = (ty.as_ref(), inferred.as_ref()) {
                            self.compatible(expected, actual, value.span(), "initializer");
                        }
                        self.declare(name, actual_type, *span, mutable);
                    }
                    None => self.error(*span, format!("cannot infer the type of '{name}'")),
                }
            }
            S::Assign { name, value, span } => {
                let actual = self.expression(value);
                match self.lookup(name).cloned() {
                    None => self.error(*span, format!("undefined variable '{name}'")),
                    Some(variable) if !variable.mutable => {
                        self.error(
                            *span,
                            format!("'{name}' is immutable and cannot be reassigned"),
                        );
                    }
                    Some(variable) => {
                        if let Some(actual) = actual {
                            self.compatible(&variable.ty, &actual, value.span(), "assignment");
                        }
                    }
                }
            }
            S::Expression { value, .. } => {
                self.expression(value);
            }
            S::Out { value, .. } => {
                if self.expression(value) == Some(T::Unit) {
                    self.error(value.span(), "cannot display a Unit value");
                }
            }
            S::Return { value, span } => match self.return_type.clone() {
                None => self.error(*span, "'return' can only be used inside a function"),
                Some(expected) => match value {
                    Some(expression) => {
                        if let Some(actual) = self.expression(expression) {
                            if expected == T::Unit {
                                self.error(*span, "Unit functions cannot return a value");
                            } else {
                                self.compatible(
                                    &expected,
                                    &actual,
                                    expression.span(),
                                    "return value",
                                );
                            }
                        }
                    }
                    None if expected != T::Unit => {
                        self.error(*span, "a value must be returned from this function");
                    }
                    None => {}
                },
            },
            S::When {
                condition,
                then_branch,
                else_branch,
                ..
            } => {
                if let Some(actual) = self.expression(condition) {
                    self.compatible(&T::Bool, &actual, condition.span(), "condition");
                }
                self.push_scope();
                for child in then_branch {
                    self.statement(child);
                }
                self.pop_scope();
                if !else_branch.is_empty() {
                    self.push_scope();
                    for child in else_branch {
                        self.statement(child);
                    }
                    self.pop_scope();
                }
            }
            S::Loop { count, body, .. } => {
                if let Some(actual) = self.expression(count) {
                    self.compatible(&T::Int, &actual, count.span(), "repeat count");
                }
                self.push_scope();
                for child in body {
                    self.statement(child);
                }
                self.pop_scope();
            }
            S::While {
                condition, body, ..
            } => {
                if let Some(actual) = self.expression(condition) {
                    self.compatible(&T::Bool, &actual, condition.span(), "while condition");
                }
                self.push_scope();
                for child in body {
                    self.statement(child);
                }
                self.pop_scope();
            }
        }
    }

    fn expression(&mut self, expression: &E) -> Option<T> {
        match expression {
            E::Integer(raw, span) => {
                if raw.replace('_', "").parse::<i64>().is_err() {
                    self.error(
                        *span,
                        "integer literal is outside the supported signed 64-bit range",
                    );
                    None
                } else {
                    Some(T::Int)
                }
            }
            E::Real(raw, span) => {
                let parsed = raw.replace('_', "").parse::<f64>();
                if !matches!(parsed, Ok(value) if value.is_finite()) {
                    self.error(
                        *span,
                        "real literal is outside the supported finite binary64 range",
                    );
                    None
                } else {
                    Some(T::Real)
                }
            }
            E::Text(_, _) => Some(T::Text),
            E::Bool(_, _) => Some(T::Bool),
            E::Identifier(name, span) => match self.lookup(name) {
                Some(variable) => Some(variable.ty.clone()),
                None => {
                    self.error(*span, format!("undefined variable '{name}'"));
                    None
                }
            },
            E::Group { expression, .. } => self.expression(expression),
            E::Unary {
                operator,
                operand,
                span,
            } => {
                let operand_type = self.expression(operand)?;
                match operator {
                    U::Positive | U::Negative if numeric(&operand_type) => Some(operand_type),
                    U::Not if operand_type == T::Bool => Some(T::Bool),
                    U::Positive | U::Negative => {
                        self.error(*span, "unary arithmetic requires a numeric operand");
                        None
                    }
                    U::Not => {
                        self.error(*span, "'not' requires a Bool operand");
                        None
                    }
                }
            }
            E::Binary {
                left,
                operator,
                right,
                span,
            } => {
                let left_type = self.expression(left);
                let right_type = self.expression(right);
                let (Some(left_type), Some(right_type)) = (left_type, right_type) else {
                    return None;
                };
                match operator {
                    B::Add if left_type == T::Text && right_type == T::Text => Some(T::Text),
                    B::Add | B::Subtract | B::Multiply | B::Divide | B::Remainder
                        if numeric(&left_type) && numeric(&right_type) =>
                    {
                        Some(promote_numeric(&left_type, &right_type))
                    }
                    B::And | B::Or if left_type == T::Bool && right_type == T::Bool => {
                        Some(T::Bool)
                    }
                    B::Equal | B::NotEqual if left_type == right_type => Some(T::Bool),
                    B::Less | B::LessEqual | B::Greater | B::GreaterEqual
                        if left_type == right_type
                            && (numeric(&left_type) || left_type == T::Text) =>
                    {
                        Some(T::Bool)
                    }
                    B::Add => {
                        self.error(*span, "'+' requires two numeric values or two Text values");
                        None
                    }
                    B::And | B::Or => {
                        self.error(*span, "logical operators require Bool operands");
                        None
                    }
                    B::Equal | B::NotEqual => {
                        self.error(*span, "equality operands must have the same type");
                        None
                    }
                    B::Less | B::LessEqual | B::Greater | B::GreaterEqual => {
                        self.error(
                            *span,
                            "comparison requires matching numeric or Text operands",
                        );
                        None
                    }
                    _ => {
                        self.error(*span, "arithmetic operators require numeric operands");
                        None
                    }
                }
            }
            E::Call {
                callee,
                arguments,
                span,
            } => {
                let E::Identifier(name, _) = callee.as_ref() else {
                    self.error(
                        *span,
                        "only named functions can be called in this language version",
                    );
                    for argument in arguments {
                        self.expression(argument);
                    }
                    return None;
                };
                if name.as_str() == BUILTIN_TO_TEXT && !self.functions.contains_key(name) {
                    return self.check_to_text(arguments, *span);
                }
                let Some(signature) = self.functions.get(name).cloned() else {
                    self.error(*span, format!("unknown function '{name}'"));
                    for argument in arguments {
                        self.expression(argument);
                    }
                    return None;
                };
                if arguments.len() != signature.parameters.len() {
                    self.error(
                        *span,
                        format!(
                            "function '{name}' expects {} argument(s), got {}",
                            signature.parameters.len(),
                            arguments.len()
                        ),
                    );
                }
                for (index, argument) in arguments.iter().enumerate() {
                    let actual = self.expression(argument);
                    if let (Some(actual), Some(expected)) =
                        (actual, signature.parameters.get(index))
                    {
                        self.compatible(expected, &actual, argument.span(), "function argument");
                    }
                }
                Some(signature.return_type)
            }
        }
    }

    /// Checks a call to the built-in `to_text`, which converts a scalar value to Text.
    fn check_to_text(&mut self, arguments: &[E], span: Span) -> Option<T> {
        let [argument] = arguments else {
            self.error(
                span,
                format!(
                    "'{BUILTIN_TO_TEXT}' expects 1 argument(s), got {}",
                    arguments.len()
                ),
            );
            return None;
        };
        match self.expression(argument)? {
            T::Int | T::Real | T::Bool | T::Text => Some(T::Text),
            other => {
                self.error(
                    argument.span(),
                    format!("'{BUILTIN_TO_TEXT}' cannot convert a value of type {other:?}"),
                );
                None
            }
        }
    }

    fn validate_type(&mut self, ty: &T, span: Span) {
        match ty {
            T::Byte => self.error(
                span,
                "type 'Byte' is reserved but not supported in the 0.2 core language",
            ),
            T::Named(name) => self.error(
                span,
                format!("unknown type '{name}'; user-defined types are not available yet"),
            ),
            _ => {}
        }
    }

    fn validate_value_type(&mut self, ty: &T, span: Span, kind: &str, name: &str) {
        if *ty == T::Unit {
            self.error(span, format!("{kind} '{name}' cannot have type Unit"));
        }
    }

    fn compatible(&mut self, expected: &T, actual: &T, span: Span, context: &str) {
        if expected != actual {
            self.error(
                span,
                format!("{context} has type {actual:?}; expected {expected:?}"),
            );
        }
    }
}

fn numeric(ty: &T) -> bool {
    matches!(ty, T::Int | T::Real)
}

fn promote_numeric(left: &T, right: &T) -> T {
    if left == &T::Real || right == &T::Real {
        T::Real
    } else {
        T::Int
    }
}

fn block_returns(statements: &[S]) -> bool {
    statements.iter().any(statement_returns)
}

fn statement_returns(statement: &S) -> bool {
    match statement {
        S::Return { .. } => true,
        S::When {
            then_branch,
            else_branch,
            ..
        } => !else_branch.is_empty() && block_returns(then_branch) && block_returns(else_branch),
        // Loops may execute zero times, so they never guarantee a return.
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use apolix_parser::parse_core;

    fn analyze_source(source: &str) -> Result<CoreSemanticModel, Vec<SemanticError>> {
        let program = parse_core(source).expect("source should parse");
        analyze_core(&program)
    }

    #[test]
    fn rejects_byte_as_an_unsupported_source_type() {
        let cases = [
            r#"apolix "ByteLocal" { main { let value: Byte := 1; } }"#,
            r#"apolix "ByteParameter" { fn read(value: Byte) -> Unit { return; } main {} }"#,
            r#"apolix "ByteReturn" { fn read() -> Byte { return 1; } main {} }"#,
        ];

        for source in cases {
            let errors = analyze_source(source).expect_err("Byte is not a supported source type");
            assert!(
                errors.iter().any(|error| {
                    error.message
                        == "type 'Byte' is reserved but not supported in the 0.2 core language"
                }),
                "unexpected diagnostics for {source}: {errors:?}"
            );
        }
    }

    #[test]
    fn byte_is_not_treated_as_a_supported_numeric_type() {
        assert!(!numeric(&T::Byte));
        assert!(numeric(&T::Int));
        assert!(numeric(&T::Real));
    }

    #[test]
    fn accepts_dot_hello_world_and_infers_variable_types() {
        assert!(analyze_source(".l \"Hello world\"\n.v count = 4\n.l count").is_ok());
    }

    #[test]
    fn rejects_reassignment_of_let_and_accepts_var_updates() {
        let immutable = r#"apolix "P" { main { let value: Int := 1; value <- 2; } }"#;
        assert!(
            analyze_source(immutable)
                .unwrap_err()
                .iter()
                .any(|e| e.message.contains("immutable"))
        );
        let mutable = r#"apolix "P" { main { var value: Int := 1; value <- 2; } }"#;
        assert!(analyze_source(mutable).is_ok());
    }

    #[test]
    fn checks_condition_types_and_loop_counts() {
        let source =
            r#"apolix "P" { main { when 1 { out("bad"); } loop true times { out("bad"); } } }"#;
        let errors = analyze_source(source).unwrap_err();
        assert!(errors.iter().any(|e| e.message.contains("condition")));
        assert!(errors.iter().any(|e| e.message.contains("repeat count")));
    }

    #[test]
    fn checks_forward_function_calls_and_argument_types() {
        let source = r#"apolix "P" {
            main { let result := twice(3); }
            fn twice(value: Int) -> Int { return value * 2; }
        }"#;
        assert!(analyze_source(source).is_ok());
        let bad = r#"apolix "P" {
            main { let result := twice("three"); }
            fn twice(value: Int) -> Int { return value * 2; }
        }"#;
        assert!(
            analyze_source(bad)
                .unwrap_err()
                .iter()
                .any(|e| e.message.contains("function argument"))
        );
    }

    #[test]
    fn enforces_return_types_and_complete_return_paths() {
        let missing =
            r#"apolix "P" { fn value(flag: Bool) -> Int { when flag { return 1; } } main {} }"#;
        assert!(
            analyze_source(missing)
                .unwrap_err()
                .iter()
                .any(|e| e.message.contains("may finish without returning"))
        );
        let complete = r#"apolix "P" {
            fn value(flag: Bool) -> Int {
                when flag { return 1; } else { return 2; }
            }
            main {}
        }"#;
        assert!(analyze_source(complete).is_ok());
    }

    #[test]
    fn nested_scopes_allow_shadowing_but_reject_same_scope_duplicates() {
        let shadow = r#"apolix "P" { main { var item: Int := 1; when true { let item: Text := "x"; out(item); } } }"#;
        assert!(analyze_source(shadow).is_ok());
        let duplicate = r#"apolix "P" { main { let item: Int := 1; var item: Int := 2; } }"#;
        assert!(
            analyze_source(duplicate)
                .unwrap_err()
                .iter()
                .any(|e| e.message.contains("already declared"))
        );
    }

    #[test]
    fn rejects_undefined_variables_and_unknown_functions() {
        let errors = analyze_source(".l missing").unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| e.message.contains("undefined variable"))
        );
        let errors = analyze_source(".l absent(1)").unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| e.message.contains("unknown function"))
        );
    }
    #[test]
    fn rejects_integer_literals_outside_signed_64_bit_range_during_analysis() {
        let source = r#"apolix "IntegerRange" { main { let value := 9223372036854775808; } }"#;
        let errors = analyze_source(source).expect_err("out-of-range Int must fail analysis");
        assert!(
            errors
                .iter()
                .any(|error| error.message.contains("signed 64-bit range"))
        );
    }

    #[test]
    fn rejects_non_finite_real_literals_during_analysis() {
        let digits = "9".repeat(400);
        let source = format!("apolix \"RealRange\" {{ main {{ let value := {digits}.0; }} }}");
        let errors = analyze_source(&source).expect_err("out-of-range Real must fail analysis");
        assert!(
            errors
                .iter()
                .any(|error| error.message.contains("finite binary64 range"))
        );
    }

    #[test]
    fn rejects_unit_parameters_and_variables_but_allows_unit_returns() {
        let parameter =
            r#"apolix "UnitParameter" { fn invalid(value: Unit) -> Unit { return; } main {} }"#;
        let errors = analyze_source(parameter).expect_err("Unit parameter must be rejected");
        assert!(errors.iter().any(|error| {
            error
                .message
                .contains("parameter 'value' cannot have type Unit")
        }));

        let variable = r#"apolix "UnitVariable" { fn nothing() -> Unit { return; } main { let value := nothing(); } }"#;
        let errors = analyze_source(variable).expect_err("Unit variable must be rejected");
        assert!(errors.iter().any(|error| {
            error
                .message
                .contains("variable 'value' cannot have type Unit")
        }));

        let valid =
            r#"apolix "UnitReturn" { fn nothing() -> Unit { return; } main { nothing(); } }"#;
        assert!(
            analyze_source(valid).is_ok(),
            "Unit return type and discarded call remain valid"
        );
    }
}

