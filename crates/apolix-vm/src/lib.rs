//! Apolix bytecode virtual machine.
//!
//! [`run`] executes a [`BytecodeProgram`] that has passed bytecode lowering and
//! verification. Calls are kept on an explicit frame stack, so deep Apolix
//! recursion is reported as a runtime error instead of overflowing the host
//! thread's stack.
//!
//! Runtime semantics where the language specification is silent:
//! - Integer arithmetic is checked. Overflow is a runtime error.
//! - Integer `/` and `%` truncate toward zero. A zero divisor is a runtime error.
//! - Mixed `Int` and `Real` operands are computed as `Real`.
//! - A `Real` division by zero, or an arithmetic result that is not finite, is a runtime error.
//! - `Text` supports `+` (concatenation) and ordering by Unicode code point.
//! - `out` writes each value on its own line. `Real` values always show a decimal point.
//! - Nested calls are limited to [`MAX_CALL_DEPTH`] frames.

use apolix_bytecode::{
    BytecodeBlock, BytecodeFunction, BytecodeInstruction, BytecodeOperation, BytecodeProgram,
    BytecodeTerminator, verify,
};
use apolix_ir::{BinaryOperator, BlockId, Constant, FunctionId, UnaryOperator, ValueId};
use apolix_lexer::Span;
use std::fmt;
use std::io::Write;

/// Maximum number of simultaneously active function frames, including `main`.
pub const MAX_CALL_DEPTH: usize = 10_000;
/// Maximum VM dispatch steps per program run, preventing unbounded loops.
pub const MAX_EXECUTION_STEPS: u64 = 10_000_000;

/// Resource limits applied to one program run.
///
/// [`Limits::default`] uses [`MAX_CALL_DEPTH`] and [`MAX_EXECUTION_STEPS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Maximum number of simultaneously active function frames, including `main`.
    pub max_call_depth: usize,
    /// Maximum number of VM dispatch steps before the run is stopped.
    pub max_execution_steps: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_call_depth: MAX_CALL_DEPTH,
            max_execution_steps: MAX_EXECUTION_STEPS,
        }
    }
}

/// A runtime value produced while executing a program.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Real(f64),
    Text(String),
    Bool(bool),
    Null,
}

/// An error raised while executing a verified program.
#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeError {
    pub message: String,
    pub span: Option<Span>,
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.span {
            Some(span) => write!(
                f,
                "{}:{}: runtime error: {}",
                span.line, span.column, self.message
            ),
            None => write!(f, "runtime error: {}", self.message),
        }
    }
}

impl std::error::Error for RuntimeError {}

fn error_at(span: Span, message: impl Into<String>) -> RuntimeError {
    RuntimeError {
        message: message.into(),
        span: Some(span),
    }
}

/// Execute `program` with the default [`Limits`], writing `out` output to `output`.
///
/// Returns `Ok(())` when `main` finishes or halts.
pub fn run(program: &BytecodeProgram, output: &mut dyn Write) -> Result<(), RuntimeError> {
    run_with_limits(program, output, &Limits::default())
}

/// Execute `program` under the given resource `limits`.
///
/// Exceeding a limit is reported as a [`RuntimeError`], never a panic.
pub fn run_with_limits(
    program: &BytecodeProgram,
    output: &mut dyn Write,
    limits: &Limits,
) -> Result<(), RuntimeError> {
    verify(program).map_err(|mut errors| {
        let error = errors.remove(0);
        error_at(error.span, format!("invalid bytecode: {}", error.message))
    })?;
    let mut steps = 0_u64;
    let mut frames = vec![Frame::new(&program.main, None)?];

    loop {
        let Some(frame) = frames.last_mut() else {
            return Ok(());
        };
        let function = frame.function;
        let Some(block) = function.blocks.get(frame.block_index) else {
            return Err(error_at(function.span, "control reached a missing block"));
        };
        let current_span = block
            .instructions
            .get(frame.instruction)
            .map_or(function.span, |instruction| instruction.span);
        steps = steps.saturating_add(1);
        if steps > limits.max_execution_steps {
            return Err(error_at(
                current_span,
                format!(
                    "execution step limit exceeded ({})",
                    limits.max_execution_steps
                ),
            ));
        }

        if let Some(instruction) = block.instructions.get(frame.instruction) {
            frame.instruction += 1;
            if let Some(call) = execute(frame, instruction, output)? {
                let callee = find_function(program, call.function)
                    .ok_or_else(|| error_at(call.span, "call to a function that does not exist"))?;
                if call.arguments.len() != callee.parameters.len() {
                    return Err(error_at(call.span, "wrong number of arguments in call"));
                }
                if frames.len() >= limits.max_call_depth {
                    return Err(error_at(
                        call.span,
                        format!(
                            "call stack overflow: more than {} nested calls",
                            limits.max_call_depth
                        ),
                    ));
                }
                let mut callee_frame = Frame::new(callee, call.destination)?;
                for (parameter, argument) in callee.parameters.iter().zip(call.arguments) {
                    set_local(
                        &mut callee_frame,
                        parameter.local.0 as usize,
                        argument,
                        call.span,
                    )?;
                }
                frames.push(callee_frame);
            }
            continue;
        }

        let span = function.span;
        let Some(terminator) = &block.terminator else {
            return Err(error_at(span, "block has no terminator"));
        };
        match terminator {
            BytecodeTerminator::Jump(target) => {
                frame.block_index = block_position(function, *target, span)?;
                frame.instruction = 0;
            }
            BytecodeTerminator::Branch {
                condition,
                then_block,
                else_block,
            } => {
                let target = match read_register(frame, *condition, span)? {
                    Value::Bool(true) => *then_block,
                    Value::Bool(false) => *else_block,
                    other => {
                        return Err(error_at(
                            span,
                            format!("condition must be Bool, found {}", type_name(&other)),
                        ));
                    }
                };
                frame.block_index = block_position(function, target, span)?;
                frame.instruction = 0;
            }
            BytecodeTerminator::Return(value) => {
                let returned = match value {
                    Some(id) => Some(read_register(frame, *id, span)?),
                    None => None,
                };
                let result_register = frame.result_register;
                frames.pop();
                match (result_register, returned) {
                    (Some(destination), Some(value)) => {
                        if let Some(caller) = frames.last_mut() {
                            write_register(caller, destination, value);
                        }
                    }
                    (Some(_), None) => {
                        return Err(error_at(span, "function returned no value"));
                    }
                    (None, _) => {}
                }
                if frames.is_empty() {
                    return Ok(());
                }
            }
            BytecodeTerminator::Halt => return Ok(()),
            BytecodeTerminator::Unreachable => {
                return Err(error_at(span, "reached unreachable code"));
            }
        }
    }
}

struct Frame<'p> {
    function: &'p BytecodeFunction,
    block_index: usize,
    instruction: usize,
    registers: Vec<Option<Value>>,
    locals: Vec<Option<Value>>,
    /// Caller register that receives this frame's return value.
    result_register: Option<ValueId>,
}

impl<'p> Frame<'p> {
    fn new(
        function: &'p BytecodeFunction,
        result_register: Option<ValueId>,
    ) -> Result<Self, RuntimeError> {
        let block_index = block_position(function, function.entry, function.span)?;
        Ok(Self {
            function,
            block_index,
            instruction: 0,
            registers: Vec::new(),
            locals: vec![None; function.locals.len()],
            result_register,
        })
    }
}

struct CallRequest {
    function: FunctionId,
    arguments: Vec<Value>,
    destination: Option<ValueId>,
    span: Span,
}

fn execute(
    frame: &mut Frame<'_>,
    instruction: &BytecodeInstruction,
    output: &mut dyn Write,
) -> Result<Option<CallRequest>, RuntimeError> {
    let span = instruction.span;
    match &instruction.operation {
        BytecodeOperation::Constant {
            destination,
            constant,
        } => {
            let value = constant_value(constant).map_err(|message| error_at(span, message))?;
            write_register(frame, *destination, value);
        }
        BytecodeOperation::LoadLocal { destination, local } => {
            let value = frame
                .locals
                .get(local.0 as usize)
                .and_then(Option::as_ref)
                .cloned()
                .ok_or_else(|| {
                    let name = frame
                        .function
                        .locals
                        .iter()
                        .find(|l| l.id == *local)
                        .map_or("?", |l| l.name.as_str());
                    error_at(span, format!("'{name}' is used before it has a value"))
                })?;
            write_register(frame, *destination, value);
        }
        BytecodeOperation::StoreLocal { local, value } => {
            let value = read_register(frame, *value, span)?;
            set_local(frame, local.0 as usize, value, span)?;
        }
        BytecodeOperation::Unary {
            destination,
            operator,
            operand,
        } => {
            let operand = read_register(frame, *operand, span)?;
            let value = unary(*operator, &operand).map_err(|message| error_at(span, message))?;
            write_register(frame, *destination, value);
        }
        BytecodeOperation::Binary {
            destination,
            operator,
            left,
            right,
        } => {
            let left = read_register(frame, *left, span)?;
            let right = read_register(frame, *right, span)?;
            let value =
                binary(*operator, &left, &right).map_err(|message| error_at(span, message))?;
            write_register(frame, *destination, value);
        }
        BytecodeOperation::Call {
            destination,
            function,
            arguments,
        } => {
            let arguments = arguments
                .iter()
                .map(|id| read_register(frame, *id, span))
                .collect::<Result<Vec<_>, _>>()?;
            return Ok(Some(CallRequest {
                function: *function,
                arguments,
                destination: *destination,
                span,
            }));
        }
        BytecodeOperation::ToText {
            destination,
            operand,
        } => {
            let value = read_register(frame, *operand, span)?;
            write_register(frame, *destination, Value::Text(display_value(&value)));
        }
        BytecodeOperation::Output { value } => {
            let value = read_register(frame, *value, span)?;
            writeln!(output, "{}", display_value(&value))
                .map_err(|error| error_at(span, format!("failed to write output: {error}")))?;
        }
    }
    Ok(None)
}

fn find_function(program: &BytecodeProgram, id: FunctionId) -> Option<&BytecodeFunction> {
    if program.main.id == id {
        return Some(&program.main);
    }
    program.functions.iter().find(|function| function.id == id)
}

fn block_position(
    function: &BytecodeFunction,
    id: BlockId,
    span: Span,
) -> Result<usize, RuntimeError> {
    if function
        .blocks
        .get(id.0 as usize)
        .is_some_and(|block: &BytecodeBlock| block.id == id)
    {
        return Ok(id.0 as usize);
    }
    function
        .blocks
        .iter()
        .position(|block| block.id == id)
        .ok_or_else(|| error_at(span, "jump to a block that does not exist"))
}

fn read_register(frame: &Frame<'_>, id: ValueId, span: Span) -> Result<Value, RuntimeError> {
    frame
        .registers
        .get(id.0 as usize)
        .and_then(Option::as_ref)
        .cloned()
        .ok_or_else(|| error_at(span, "an operand has no value"))
}

fn write_register(frame: &mut Frame<'_>, id: ValueId, value: Value) {
    let index = id.0 as usize;
    if frame.registers.len() <= index {
        frame.registers.resize(index + 1, None);
    }
    frame.registers[index] = Some(value);
}

fn set_local(
    frame: &mut Frame<'_>,
    index: usize,
    value: Value,
    span: Span,
) -> Result<(), RuntimeError> {
    match frame.locals.get_mut(index) {
        Some(slot) => {
            *slot = Some(value);
            Ok(())
        }
        None => Err(error_at(span, "assignment to a local that does not exist")),
    }
}

fn constant_value(constant: &Constant) -> Result<Value, String> {
    match constant {
        Constant::Int(value) => Ok(Value::Int(*value)),
        Constant::Real(raw) => {
            let value: f64 = raw
                .replace('_', "")
                .parse()
                .map_err(|_| format!("invalid Real literal '{raw}'"))?;
            check_real(value)
        }
        Constant::Text(text) => Ok(Value::Text(text.clone())),
        Constant::Bool(value) => Ok(Value::Bool(*value)),
        Constant::Null => Ok(Value::Null),
    }
}

fn check_real(value: f64) -> Result<Value, String> {
    if value.is_finite() {
        Ok(Value::Real(value))
    } else {
        Err("Real value is not finite (out of range)".to_owned())
    }
}

fn unary(operator: UnaryOperator, operand: &Value) -> Result<Value, String> {
    match (operator, operand) {
        (UnaryOperator::Positive, Value::Int(value)) => Ok(Value::Int(*value)),
        (UnaryOperator::Positive, Value::Real(value)) => Ok(Value::Real(*value)),
        (UnaryOperator::Negative, Value::Int(value)) => value
            .checked_neg()
            .map(Value::Int)
            .ok_or_else(|| "integer overflow".to_owned()),
        (UnaryOperator::Negative, Value::Real(value)) => check_real(-value),
        (UnaryOperator::Not, Value::Bool(value)) => Ok(Value::Bool(!value)),
        _ => Err(format!(
            "operator cannot be applied to {}",
            type_name(operand)
        )),
    }
}

fn binary(operator: BinaryOperator, left: &Value, right: &Value) -> Result<Value, String> {
    match (left, right) {
        (Value::Int(a), Value::Int(b)) => int_binary(operator, *a, *b),
        (Value::Int(_) | Value::Real(_), Value::Int(_) | Value::Real(_)) => {
            real_binary(operator, as_real(left), as_real(right))
        }
        (Value::Text(a), Value::Text(b)) => text_binary(operator, a, b),
        (Value::Bool(a), Value::Bool(b)) => bool_binary(operator, *a, *b),
        (Value::Null, Value::Null) => match operator {
            BinaryOperator::Equal => Ok(Value::Bool(true)),
            BinaryOperator::NotEqual => Ok(Value::Bool(false)),
            _ => Err("only equality is supported for Null values".to_owned()),
        },
        _ => Err(format!(
            "operator cannot be applied to {} and {}",
            type_name(left),
            type_name(right)
        )),
    }
}

fn int_binary(operator: BinaryOperator, a: i64, b: i64) -> Result<Value, String> {
    let overflow = || "integer overflow".to_owned();
    let zero = || "division by zero".to_owned();
    Ok(match operator {
        BinaryOperator::Add => Value::Int(a.checked_add(b).ok_or_else(overflow)?),
        BinaryOperator::Subtract => Value::Int(a.checked_sub(b).ok_or_else(overflow)?),
        BinaryOperator::Multiply => Value::Int(a.checked_mul(b).ok_or_else(overflow)?),
        BinaryOperator::Divide => {
            if b == 0 {
                return Err(zero());
            }
            Value::Int(a.checked_div(b).ok_or_else(overflow)?)
        }
        BinaryOperator::Remainder => {
            if b == 0 {
                return Err(zero());
            }
            Value::Int(a.checked_rem(b).ok_or_else(overflow)?)
        }
        BinaryOperator::Equal => Value::Bool(a == b),
        BinaryOperator::NotEqual => Value::Bool(a != b),
        BinaryOperator::Less => Value::Bool(a < b),
        BinaryOperator::LessEqual => Value::Bool(a <= b),
        BinaryOperator::Greater => Value::Bool(a > b),
        BinaryOperator::GreaterEqual => Value::Bool(a >= b),
        BinaryOperator::And | BinaryOperator::Or => {
            return Err("logical operators require Bool operands".to_owned());
        }
    })
}

fn real_binary(operator: BinaryOperator, a: f64, b: f64) -> Result<Value, String> {
    let zero = || "division by zero".to_owned();
    match operator {
        BinaryOperator::Add => check_real(a + b),
        BinaryOperator::Subtract => check_real(a - b),
        BinaryOperator::Multiply => check_real(a * b),
        BinaryOperator::Divide => {
            if b == 0.0 {
                return Err(zero());
            }
            check_real(a / b)
        }
        BinaryOperator::Remainder => {
            if b == 0.0 {
                return Err(zero());
            }
            check_real(a % b)
        }
        BinaryOperator::Equal => Ok(Value::Bool(a == b)),
        BinaryOperator::NotEqual => Ok(Value::Bool(a != b)),
        BinaryOperator::Less => Ok(Value::Bool(a < b)),
        BinaryOperator::LessEqual => Ok(Value::Bool(a <= b)),
        BinaryOperator::Greater => Ok(Value::Bool(a > b)),
        BinaryOperator::GreaterEqual => Ok(Value::Bool(a >= b)),
        BinaryOperator::And | BinaryOperator::Or => {
            Err("logical operators require Bool operands".to_owned())
        }
    }
}

fn text_binary(operator: BinaryOperator, a: &str, b: &str) -> Result<Value, String> {
    Ok(match operator {
        BinaryOperator::Add => Value::Text(format!("{a}{b}")),
        BinaryOperator::Equal => Value::Bool(a == b),
        BinaryOperator::NotEqual => Value::Bool(a != b),
        BinaryOperator::Less => Value::Bool(a < b),
        BinaryOperator::LessEqual => Value::Bool(a <= b),
        BinaryOperator::Greater => Value::Bool(a > b),
        BinaryOperator::GreaterEqual => Value::Bool(a >= b),
        _ => return Err("operator cannot be applied to Text operands".to_owned()),
    })
}

fn bool_binary(operator: BinaryOperator, a: bool, b: bool) -> Result<Value, String> {
    Ok(match operator {
        BinaryOperator::And => Value::Bool(a && b),
        BinaryOperator::Or => Value::Bool(a || b),
        BinaryOperator::Equal => Value::Bool(a == b),
        BinaryOperator::NotEqual => Value::Bool(a != b),
        _ => return Err("operator cannot be applied to Bool operands".to_owned()),
    })
}

fn as_real(value: &Value) -> f64 {
    match value {
        Value::Int(value) => *value as f64,
        Value::Real(value) => *value,
        Value::Text(_) | Value::Bool(_) | Value::Null => f64::NAN,
    }
}

fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Int(_) => "Int",
        Value::Real(_) => "Real",
        Value::Text(_) => "Text",
        Value::Bool(_) => "Bool",
        Value::Null => "Null",
    }
}

fn display_value(value: &Value) -> String {
    match value {
        Value::Int(value) => value.to_string(),
        Value::Real(value) => {
            let text = value.to_string();
            if text.contains(['.', 'e', 'E']) {
                text
            } else {
                format!("{text}.0")
            }
        }
        Value::Text(text) => text.clone(),
        Value::Bool(value) => value.to_string(),
        Value::Null => "null".to_owned(),
    }
}

#[cfg(test)]
mod null_tests {
    use super::*;
    use apolix_compiler::compile;

    #[test]
    fn null_values_run_compare_convert_and_round_trip() {
        let source = r#"apolix "NullRuntime" { main {
            let missing: Null := null;
            out(missing);
            out(null == null);
            out(null != null);
            out(to_text(null));
        } }"#;
        let program = compile(source).expect("Null program compiles");
        let bytes = apolix_bytecode::encode(&program).expect("Null bytecode encodes");
        let decoded = apolix_bytecode::decode(&bytes).expect("Null bytecode decodes");
        let mut output = Vec::new();
        run(&decoded, &mut output).expect("Null program runs");
        assert_eq!(
            String::from_utf8(output).unwrap(),
            "null\ntrue\nfalse\nnull\n"
        );
    }
}
