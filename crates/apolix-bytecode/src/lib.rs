//! Typed Apolix bytecode model, IR lowering, and structural verification.
//!
//! The bytecode model includes bounded APXB 0.1 binary serialization.
//! VM execution remains a separate milestone.

use apolix_ir::{
    BinaryOperator, BlockId, Constant, FunctionId, Instruction, InstructionKind, IrFunction,
    IrProgram, IrType, LocalId, Terminator, UnaryOperator, ValueId, validate as validate_ir,
};
use apolix_lexer::Span;
use std::collections::{HashMap, HashSet};
use std::fmt;

pub const BYTECODE_VERSION: u16 = 3;
pub const MIN_BYTECODE_VERSION: u16 = 1;

/// Resource ceilings enforced before a bytecode program can reach the VM.
pub const MAX_FUNCTIONS: usize = 10_000;
pub const MAX_BLOCKS_PER_FUNCTION: usize = 65_536;
pub const MAX_LOCALS_PER_FUNCTION: usize = 65_536;
pub const MAX_REGISTERS_PER_FUNCTION: u32 = 65_536;
pub const MAX_INSTRUCTIONS_PER_FUNCTION: usize = 1_000_000;
pub const MAX_ARGUMENTS_PER_CALL: usize = 65_536;
pub const BYTECODE_MAGIC: [u8; 4] = *b"APXB";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BytecodeProgram {
    pub version: u16,
    pub name: String,
    pub functions: Vec<BytecodeFunction>,
    pub main: BytecodeFunction,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BytecodeParameter {
    pub name: String,
    pub local: LocalId,
    pub ty: IrType,
    pub span: Span,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BytecodeLocal {
    pub id: LocalId,
    pub name: String,
    pub ty: IrType,
    pub mutable: bool,
    pub parameter: bool,
    pub span: Span,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BytecodeFunction {
    pub id: FunctionId,
    pub name: String,
    pub parameters: Vec<BytecodeParameter>,
    pub return_type: IrType,
    pub locals: Vec<BytecodeLocal>,
    pub blocks: Vec<BytecodeBlock>,
    pub entry: BlockId,
    pub span: Span,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BytecodeBlock {
    pub id: BlockId,
    pub instructions: Vec<BytecodeInstruction>,
    pub terminator: Option<BytecodeTerminator>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BytecodeInstruction {
    pub operation: BytecodeOperation,
    pub span: Span,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BytecodeOperation {
    Constant {
        destination: ValueId,
        constant: Constant,
    },
    LoadLocal {
        destination: ValueId,
        local: LocalId,
    },
    StoreLocal {
        local: LocalId,
        value: ValueId,
    },
    Unary {
        destination: ValueId,
        operator: UnaryOperator,
        operand: ValueId,
    },
    Binary {
        destination: ValueId,
        operator: BinaryOperator,
        left: ValueId,
        right: ValueId,
    },
    Call {
        destination: Option<ValueId>,
        function: FunctionId,
        arguments: Vec<ValueId>,
    },
    Output {
        value: ValueId,
    },
    ToText {
        destination: ValueId,
        operand: ValueId,
    },
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BytecodeTerminator {
    Jump(BlockId),
    Branch {
        condition: ValueId,
        then_block: BlockId,
        else_block: BlockId,
    },
    Return(Option<ValueId>),
    Halt,
    Unreachable,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BytecodeError {
    pub message: String,
    pub span: Span,
}
impl fmt::Display for BytecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}: {}",
            self.span.line, self.span.column, self.message
        )
    }
}
impl std::error::Error for BytecodeError {}

/// Convert structurally valid IR to version-1 typed bytecode.
pub fn lower(program: &IrProgram) -> Result<BytecodeProgram, Vec<BytecodeError>> {
    validate_ir(program).map_err(|errors| {
        errors
            .into_iter()
            .map(|e| BytecodeError {
                message: format!("invalid input IR: {}", e.message),
                span: e.span,
            })
            .collect::<Vec<_>>()
    })?;
    let mut errors = Vec::new();
    let mut functions = Vec::with_capacity(program.functions.len());
    for function in &program.functions {
        match lower_function(function) {
            Ok(lowered) => functions.push(lowered),
            Err(mut function_errors) => errors.append(&mut function_errors),
        }
    }
    let main = match lower_function(&program.main) {
        Ok(lowered) => Some(lowered),
        Err(mut main_errors) => {
            errors.append(&mut main_errors);
            None
        }
    };
    let (Some(main), true) = (main, errors.is_empty()) else {
        return Err(errors);
    };

    let result = BytecodeProgram {
        version: BYTECODE_VERSION,
        name: program.name.clone(),
        functions,
        main,
    };
    verify(&result)?;
    Ok(result)
}

fn lower_function(f: &IrFunction) -> Result<BytecodeFunction, Vec<BytecodeError>> {
    let mut errors = Vec::new();
    let blocks = f
        .blocks
        .iter()
        .map(|block| BytecodeBlock {
            id: block.id,
            instructions: lower_instructions(&block.instructions, &mut errors),
            terminator: block.terminator.as_ref().map(lower_terminator),
        })
        .collect();
    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(BytecodeFunction {
        id: f.id,
        name: f.name.clone(),
        parameters: f
            .parameters
            .iter()
            .map(|parameter| BytecodeParameter {
                name: parameter.name.clone(),
                local: parameter.local,
                ty: parameter.ty.clone(),
                span: parameter.span,
            })
            .collect(),
        return_type: f.return_type.clone(),
        locals: f
            .locals
            .iter()
            .map(|local| BytecodeLocal {
                id: local.id,
                name: local.name.clone(),
                ty: local.ty.clone(),
                mutable: local.mutable,
                parameter: local.parameter,
                span: local.span,
            })
            .collect(),
        blocks,
        entry: f.entry,
        span: f.span,
    })
}

fn lower_instructions(
    instructions: &[Instruction],
    errors: &mut Vec<BytecodeError>,
) -> Vec<BytecodeInstruction> {
    let mut lowered = Vec::with_capacity(instructions.len());
    for instruction in instructions {
        match lower_operation(&instruction.kind, instruction.result) {
            Ok(operation) => lowered.push(BytecodeInstruction {
                operation,
                span: instruction.span,
            }),
            Err(message) => errors.push(BytecodeError {
                message,
                span: instruction.span,
            }),
        }
    }
    lowered
}

fn require_result(result: Option<ValueId>, what: &str) -> Result<ValueId, String> {
    result.ok_or_else(|| format!("internal error: {what} instruction has no result register"))
}

fn lower_operation(
    kind: &InstructionKind,
    result: Option<ValueId>,
) -> Result<BytecodeOperation, String> {
    Ok(match kind {
        InstructionKind::Constant(c) => BytecodeOperation::Constant {
            destination: require_result(result, "constant")?,
            constant: c.clone(),
        },
        InstructionKind::LoadLocal(local) => BytecodeOperation::LoadLocal {
            destination: require_result(result, "load")?,
            local: *local,
        },
        InstructionKind::StoreLocal { local, value } => BytecodeOperation::StoreLocal {
            local: *local,
            value: *value,
        },
        InstructionKind::Unary { operator, operand } => BytecodeOperation::Unary {
            destination: require_result(result, "unary")?,
            operator: *operator,
            operand: *operand,
        },
        InstructionKind::Binary {
            operator,
            left,
            right,
        } => BytecodeOperation::Binary {
            destination: require_result(result, "binary")?,
            operator: *operator,
            left: *left,
            right: *right,
        },
        InstructionKind::Call {
            function,
            arguments,
        } => BytecodeOperation::Call {
            destination: result,
            function: *function,
            arguments: arguments.clone(),
        },
        InstructionKind::Output(value) => BytecodeOperation::Output { value: *value },
        InstructionKind::ToText(operand) => BytecodeOperation::ToText {
            destination: require_result(result, "to_text")?,
            operand: *operand,
        },
    })
}

fn lower_terminator(t: &Terminator) -> BytecodeTerminator {
    match t {
        Terminator::Jump(b) => BytecodeTerminator::Jump(*b),
        Terminator::Branch {
            condition,
            then_block,
            else_block,
        } => BytecodeTerminator::Branch {
            condition: *condition,
            then_block: *then_block,
            else_block: *else_block,
        },
        Terminator::Return(v) => BytecodeTerminator::Return(*v),
        Terminator::Halt => BytecodeTerminator::Halt,
        Terminator::Unreachable => BytecodeTerminator::Unreachable,
    }
}
fn constant_type(c: &Constant) -> IrType {
    match c {
        Constant::Int(_) => IrType::Int,
        Constant::Real(_) => IrType::Real,
        Constant::Text(_) => IrType::Text,
        Constant::Bool(_) => IrType::Bool,
        Constant::Null => IrType::Null,
    }
}

/// Verify format version, CFG structure, bytecode SSA dominance, signatures, and VM resource ceilings.
/// IR-level dominance verification and VM runtime safety checks are future work; see docs/BYTECODE_SPEC.md.
pub fn verify(program: &BytecodeProgram) -> Result<(), Vec<BytecodeError>> {
    let mut errors = Vec::new();
    if !(MIN_BYTECODE_VERSION..=BYTECODE_VERSION).contains(&program.version) {
        errors.push(err(
            program.main.span,
            format!(
                "unsupported bytecode version {}; expected {}",
                program.version, BYTECODE_VERSION
            ),
        ));
    }
    if program.functions.len().saturating_add(1) > MAX_FUNCTIONS {
        errors.push(err(
            program.main.span,
            format!("function count exceeds limit ({MAX_FUNCTIONS})"),
        ));
    }
    let mut functions = HashMap::new();
    for f in &program.functions {
        if functions.insert(f.id, f).is_some() {
            errors.push(err(f.span, "duplicate function identifier"));
        }
    }
    if functions.contains_key(&program.main.id) {
        errors.push(err(
            program.main.span,
            "main function identifier collides with a user function",
        ));
    }
    functions.insert(program.main.id, &program.main);
    for f in functions.values() {
        if program.version < 2
            && f.blocks
                .iter()
                .flat_map(|block| &block.instructions)
                .any(|instruction| {
                    matches!(&instruction.operation, BytecodeOperation::ToText { .. })
                })
        {
            errors.push(err(f.span, "ToText requires APXB version 0.2 or newer"));
        }
        if program.version < 3
            && (f.return_type == IrType::Null
                || f.parameters
                    .iter()
                    .any(|parameter| parameter.ty == IrType::Null)
                || f.locals.iter().any(|local| local.ty == IrType::Null)
                || f.blocks
                    .iter()
                    .flat_map(|block| &block.instructions)
                    .any(|instruction| {
                        matches!(
                            &instruction.operation,
                            BytecodeOperation::Constant {
                                constant: Constant::Null,
                                ..
                            }
                        )
                    }))
        {
            errors.push(err(f.span, "Null requires APXB version 0.3 or newer"));
        }
        verify_function(f, &functions, &mut errors);
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn verify_function(
    f: &BytecodeFunction,
    functions: &HashMap<FunctionId, &BytecodeFunction>,
    errors: &mut Vec<BytecodeError>,
) {
    let blocks: HashSet<_> = f.blocks.iter().map(|b| b.id).collect();
    if !blocks.contains(&f.entry) {
        errors.push(err(f.span, "entry block does not exist"));
    }
    if blocks.len() != f.blocks.len() {
        errors.push(err(f.span, "duplicate block identifier"));
    }
    if f.blocks.len() > MAX_BLOCKS_PER_FUNCTION {
        errors.push(err(
            f.span,
            format!("block count exceeds limit ({MAX_BLOCKS_PER_FUNCTION})"),
        ));
    }
    if f.locals.len() > MAX_LOCALS_PER_FUNCTION {
        errors.push(err(
            f.span,
            format!("local count exceeds limit ({MAX_LOCALS_PER_FUNCTION})"),
        ));
    }
    let instruction_count = f.blocks.iter().fold(0usize, |sum, block| {
        sum.saturating_add(block.instructions.len())
    });
    if instruction_count > MAX_INSTRUCTIONS_PER_FUNCTION {
        errors.push(err(
            f.span,
            format!("instruction count exceeds limit ({MAX_INSTRUCTIONS_PER_FUNCTION})"),
        ));
    }
    for (index, local) in f.locals.iter().enumerate() {
        if local.id.0 as usize != index {
            errors.push(err(
                local.span,
                "local identifiers must be contiguous and match their slots",
            ));
        }
    }
    let locals: HashMap<_, _> = f.locals.iter().map(|l| (l.id, l)).collect();
    if locals.len() != f.locals.len() {
        errors.push(err(f.span, "duplicate local slot identifier"));
    }
    for p in &f.parameters {
        match locals.get(&p.local) {
            Some(l) if l.parameter && l.ty == p.ty => {}
            _ => errors.push(err(p.span, "parameter does not match its local slot")),
        }
    }
    let mut defs: HashMap<ValueId, IrType> = HashMap::new();
    for block in &f.blocks {
        if block.terminator.is_none() {
            errors.push(err(f.span, "block has no terminator"));
        }
        for ins in &block.instructions {
            let span = ins.span;
            match &ins.operation {
                BytecodeOperation::Constant {
                    destination,
                    constant,
                } => {
                    let ty = constant_type(constant);
                    define(*destination, ty.clone(), &ty, span, &mut defs, errors);
                }
                BytecodeOperation::LoadLocal { destination, local } => match locals.get(local) {
                    Some(l) => define(*destination, l.ty.clone(), &l.ty, span, &mut defs, errors),
                    None => errors.push(err(span, "load references an unknown local")),
                },
                BytecodeOperation::StoreLocal { local, value } => match locals.get(local) {
                    Some(l) => match value_type(*value, span, &defs, errors) {
                        Some(t) if t == l.ty => {}
                        Some(_) => {
                            errors.push(err(span, "stored value type does not match local type"))
                        }
                        None => {}
                    },
                    None => errors.push(err(span, "store references an unknown local")),
                },
                BytecodeOperation::Unary {
                    destination,
                    operator,
                    operand,
                } => {
                    let ty = value_type(*operand, span, &defs, errors);
                    let expected = match (operator, ty) {
                        (UnaryOperator::Not, Some(IrType::Bool)) => Some(IrType::Bool),
                        (
                            UnaryOperator::Positive | UnaryOperator::Negative,
                            Some(t @ (IrType::Int | IrType::Real | IrType::Byte)),
                        ) => Some(t),
                        _ => None,
                    };
                    match expected {
                        Some(t) => define(*destination, t.clone(), &t, span, &mut defs, errors),
                        None => errors.push(err(span, "invalid unary operand type")),
                    }
                }
                BytecodeOperation::Binary {
                    destination,
                    operator,
                    left,
                    right,
                } => {
                    let a = value_type(*left, span, &defs, errors);
                    let b = value_type(*right, span, &defs, errors);
                    if let (Some(a), Some(b)) = (a, b) {
                        match binary_type(*operator, &a, &b) {
                            Some(t) => define(*destination, t.clone(), &t, span, &mut defs, errors),
                            None => errors.push(err(span, "invalid binary operand types")),
                        }
                    }
                }
                BytecodeOperation::Call {
                    destination,
                    function,
                    arguments,
                } => match functions.get(function) {
                    Some(callee) => {
                        if arguments.len() > MAX_ARGUMENTS_PER_CALL {
                            errors.push(err(
                                span,
                                format!(
                                    "call argument count exceeds limit ({MAX_ARGUMENTS_PER_CALL})"
                                ),
                            ));
                        }
                        if arguments.len() != callee.parameters.len() {
                            errors.push(err(span, "call argument count does not match signature"));
                        }
                        for (index, arg) in arguments.iter().enumerate() {
                            let actual = value_type(*arg, span, &defs, errors);
                            if let (Some(actual), Some(param)) =
                                (actual, callee.parameters.get(index))
                                && actual != param.ty
                            {
                                errors
                                    .push(err(span, "call argument type does not match parameter"));
                            }
                        }
                        match (&callee.return_type, destination) {
                            (IrType::Unit, None) => {}
                            (IrType::Unit, Some(_)) => {
                                errors.push(err(span, "Unit call must not define a register"))
                            }
                            (_, None) => {
                                errors.push(err(span, "non-Unit call must define a register"))
                            }
                            (ty, Some(id)) => define(*id, ty.clone(), ty, span, &mut defs, errors),
                        }
                    }
                    None => errors.push(err(span, "call references an unknown function")),
                },
                BytecodeOperation::Output { value } => {
                    value_type(*value, span, &defs, errors);
                }
                BytecodeOperation::ToText {
                    destination,
                    operand,
                } => match value_type(*operand, span, &defs, errors) {
                    Some(
                        IrType::Int | IrType::Real | IrType::Bool | IrType::Text | IrType::Null,
                    ) => {
                        define(
                            *destination,
                            IrType::Text,
                            &IrType::Text,
                            span,
                            &mut defs,
                            errors,
                        );
                    }
                    _ => errors.push(err(
                        span,
                        "ToText operand must be Int, Real, Bool, Text or Null",
                    )),
                },
            }
        }
        if let Some(t) = &block.terminator {
            match t {
                BytecodeTerminator::Jump(target) => target_check(*target, &blocks, f.span, errors),
                BytecodeTerminator::Branch {
                    condition,
                    then_block,
                    else_block,
                } => {
                    if value_type(*condition, f.span, &defs, errors) != Some(IrType::Bool) {
                        errors.push(err(f.span, "branch condition must be Bool"));
                    }
                    target_check(*then_block, &blocks, f.span, errors);
                    target_check(*else_block, &blocks, f.span, errors);
                }
                BytecodeTerminator::Return(value) => match (value, &f.return_type) {
                    (None, IrType::Unit) => {}
                    (Some(id), ty)
                        if value_type(*id, f.span, &defs, errors).as_ref() == Some(ty) => {}
                    _ => errors.push(err(
                        f.span,
                        "return value does not match function return type",
                    )),
                },
                BytecodeTerminator::Halt if f.name == "__apolix_main" => {}
                BytecodeTerminator::Halt => errors.push(err(f.span, "Halt is only valid in main")),
                BytecodeTerminator::Unreachable => {}
            }
        }
    }
    verify_ssa_dominance(f, errors);
}

#[derive(Clone, Copy)]
struct DefinitionLocation {
    block: BlockId,
    instruction: usize,
}

fn operation_definition(operation: &BytecodeOperation) -> Option<ValueId> {
    match operation {
        BytecodeOperation::Constant { destination, .. }
        | BytecodeOperation::LoadLocal { destination, .. }
        | BytecodeOperation::Unary { destination, .. }
        | BytecodeOperation::Binary { destination, .. }
        | BytecodeOperation::ToText { destination, .. } => Some(*destination),
        BytecodeOperation::Call { destination, .. } => *destination,
        BytecodeOperation::StoreLocal { .. } | BytecodeOperation::Output { .. } => None,
    }
}

fn operation_uses(operation: &BytecodeOperation) -> Vec<ValueId> {
    match operation {
        BytecodeOperation::Constant { .. } | BytecodeOperation::LoadLocal { .. } => Vec::new(),
        BytecodeOperation::StoreLocal { value, .. } | BytecodeOperation::Output { value } => {
            vec![*value]
        }
        BytecodeOperation::Unary { operand, .. } | BytecodeOperation::ToText { operand, .. } => {
            vec![*operand]
        }
        BytecodeOperation::Binary { left, right, .. } => vec![*left, *right],
        BytecodeOperation::Call { arguments, .. } => arguments.clone(),
    }
}

/// Check that each register use is dominated by its unique definition.
/// Unreachable blocks are checked for local instruction order, but are not
/// allowed to establish dominance over reachable code.
fn verify_ssa_dominance(f: &BytecodeFunction, errors: &mut Vec<BytecodeError>) {
    let block_ids: HashSet<BlockId> = f.blocks.iter().map(|block| block.id).collect();
    if !block_ids.contains(&f.entry) || block_ids.len() != f.blocks.len() {
        return;
    }

    let blocks: HashMap<BlockId, &BytecodeBlock> =
        f.blocks.iter().map(|block| (block.id, block)).collect();
    let mut predecessors: HashMap<BlockId, Vec<BlockId>> = HashMap::new();
    for block in &f.blocks {
        let successors: Vec<BlockId> = match block.terminator.as_ref() {
            Some(BytecodeTerminator::Jump(target)) => vec![*target],
            Some(BytecodeTerminator::Branch {
                then_block,
                else_block,
                ..
            }) => vec![*then_block, *else_block],
            Some(
                BytecodeTerminator::Return(_)
                | BytecodeTerminator::Halt
                | BytecodeTerminator::Unreachable,
            )
            | None => Vec::new(),
        };
        for successor in successors {
            if block_ids.contains(&successor) {
                predecessors.entry(successor).or_default().push(block.id);
            }
        }
    }

    // Discover reachable blocks and build reverse postorder without recursion.
    // This keeps verification safe even for adversarially deep control-flow graphs.
    let mut reachable = HashSet::new();
    let mut postorder = Vec::new();
    let mut pending = vec![(f.entry, false)];
    while let Some((id, expanded)) = pending.pop() {
        if expanded {
            postorder.push(id);
            continue;
        }
        if !reachable.insert(id) {
            continue;
        }
        pending.push((id, true));
        if let Some(block) = blocks.get(&id) {
            let successors: Vec<BlockId> = match block.terminator.as_ref() {
                Some(BytecodeTerminator::Jump(target)) => vec![*target],
                Some(BytecodeTerminator::Branch {
                    then_block,
                    else_block,
                    ..
                }) => vec![*then_block, *else_block],
                Some(
                    BytecodeTerminator::Return(_)
                    | BytecodeTerminator::Halt
                    | BytecodeTerminator::Unreachable,
                )
                | None => Vec::new(),
            };
            for successor in successors.into_iter().rev() {
                if block_ids.contains(&successor) && !reachable.contains(&successor) {
                    pending.push((successor, false));
                }
            }
        }
    }
    let reverse_postorder: Vec<BlockId> = postorder.into_iter().rev().collect();
    let order: HashMap<BlockId, usize> = reverse_postorder
        .iter()
        .enumerate()
        .map(|(index, id)| (*id, index))
        .collect();

    // Cooper-Harvey-Kennedy immediate-dominator iteration uses O(V + E) storage.
    // Avoid a full HashSet of dominators per block: that becomes quadratic and can
    // exhaust memory on a small, valid APXB file with many basic blocks.
    let mut immediate_dominators = HashMap::new();
    immediate_dominators.insert(f.entry, f.entry);
    loop {
        let mut changed = false;
        for block in reverse_postorder.iter().copied().skip(1) {
            let mut incoming = predecessors
                .get(&block)
                .into_iter()
                .flatten()
                .copied()
                .filter(|predecessor| immediate_dominators.contains_key(predecessor));
            let Some(first) = incoming.next() else {
                continue;
            };
            let mut new_idom = first;
            for predecessor in incoming {
                if let Some(intersection) =
                    intersect_dominators(new_idom, predecessor, &immediate_dominators, &order)
                {
                    new_idom = intersection;
                }
            }
            if immediate_dominators.get(&block) != Some(&new_idom) {
                immediate_dominators.insert(block, new_idom);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    let mut definitions: HashMap<ValueId, DefinitionLocation> = HashMap::new();
    for block in &f.blocks {
        for (index, instruction) in block.instructions.iter().enumerate() {
            if let Some(value) = operation_definition(&instruction.operation) {
                definitions.entry(value).or_insert(DefinitionLocation {
                    block: block.id,
                    instruction: index,
                });
            }
        }
    }

    let mut check_use = |value: ValueId, use_block: BlockId, use_index: usize, span: Span| {
        if value.0 >= MAX_REGISTERS_PER_FUNCTION {
            errors.push(err(
                span,
                format!("register identifier exceeds limit ({MAX_REGISTERS_PER_FUNCTION})"),
            ));
            return;
        }
        let Some(definition) = definitions.get(&value) else {
            // The structural/type pass already reports undefined registers.
            return;
        };
        if definition.block == use_block {
            if definition.instruction >= use_index {
                errors.push(err(
                    span,
                    format!("register %{} is used before its definition", value.0),
                ));
            }
            return;
        }
        if !reachable.contains(&use_block) {
            return;
        }

        let mut cursor = Some(use_block);
        let mut dominated = false;
        while let Some(block) = cursor {
            if block == definition.block {
                dominated = true;
                break;
            }
            if block == f.entry {
                break;
            }
            cursor = immediate_dominators.get(&block).copied();
        }
        if !reachable.contains(&definition.block) || !dominated {
            errors.push(err(
                span,
                format!(
                    "definition of register %{} does not dominate its use",
                    value.0
                ),
            ));
        }
    };

    for block in &f.blocks {
        for (index, instruction) in block.instructions.iter().enumerate() {
            for value in operation_uses(&instruction.operation) {
                check_use(value, block.id, index, instruction.span);
            }
        }
        let terminator_index = block.instructions.len();
        if let Some(terminator) = block.terminator.as_ref() {
            let span = block
                .instructions
                .last()
                .map_or(f.span, |instruction| instruction.span);
            match terminator {
                BytecodeTerminator::Branch { condition, .. } => {
                    check_use(*condition, block.id, terminator_index, span);
                }
                BytecodeTerminator::Return(Some(value)) => {
                    check_use(*value, block.id, terminator_index, span);
                }
                _ => {}
            }
        }
    }
}

fn intersect_dominators(
    mut left: BlockId,
    mut right: BlockId,
    immediate_dominators: &HashMap<BlockId, BlockId>,
    order: &HashMap<BlockId, usize>,
) -> Option<BlockId> {
    while left != right {
        while order.get(&left)? > order.get(&right)? {
            left = *immediate_dominators.get(&left)?;
        }
        while order.get(&right)? > order.get(&left)? {
            right = *immediate_dominators.get(&right)?;
        }
    }
    Some(left)
}

fn define(
    id: ValueId,
    actual: IrType,
    declared: &IrType,
    span: Span,
    defs: &mut HashMap<ValueId, IrType>,
    errors: &mut Vec<BytecodeError>,
) {
    if id.0 >= MAX_REGISTERS_PER_FUNCTION {
        errors.push(err(
            span,
            format!("register identifier exceeds limit ({MAX_REGISTERS_PER_FUNCTION})"),
        ));
        return;
    }
    if &actual != declared {
        errors.push(err(span, "operation result type mismatch"));
    }
    if defs.insert(id, actual).is_some() {
        errors.push(err(span, "virtual register is defined more than once"));
    }
}
fn value_type(
    id: ValueId,
    span: Span,
    defs: &HashMap<ValueId, IrType>,
    errors: &mut Vec<BytecodeError>,
) -> Option<IrType> {
    if id.0 >= MAX_REGISTERS_PER_FUNCTION {
        errors.push(err(
            span,
            format!("register identifier exceeds limit ({MAX_REGISTERS_PER_FUNCTION})"),
        ));
        return None;
    }
    match defs.get(&id) {
        Some(t) => Some(t.clone()),
        None => {
            errors.push(err(span, "reference to undefined virtual register"));
            None
        }
    }
}
fn target_check(
    id: BlockId,
    blocks: &HashSet<BlockId>,
    span: Span,
    errors: &mut Vec<BytecodeError>,
) {
    if !blocks.contains(&id) {
        errors.push(err(span, "control-flow target does not exist"));
    }
}
fn binary_type(op: BinaryOperator, a: &IrType, b: &IrType) -> Option<IrType> {
    use BinaryOperator::*;
    let numeric = |t: &IrType| matches!(t, IrType::Int | IrType::Real | IrType::Byte);
    match op {
        Add if a == &IrType::Text && b == &IrType::Text => Some(IrType::Text),
        Add | Subtract | Multiply | Divide | Remainder if numeric(a) && numeric(b) => {
            Some(if a == &IrType::Real || b == &IrType::Real {
                IrType::Real
            } else {
                IrType::Int
            })
        }
        And | Or if a == &IrType::Bool && b == &IrType::Bool => Some(IrType::Bool),
        Equal | NotEqual if a == b => Some(IrType::Bool),
        Less | LessEqual | Greater | GreaterEqual
            if a == b && (numeric(a) || a == &IrType::Text) =>
        {
            Some(IrType::Bool)
        }
        _ => None,
    }
}
fn err(span: Span, message: impl Into<String>) -> BytecodeError {
    BytecodeError {
        message: message.into(),
        span,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use apolix_parser::parse_core;
    use apolix_semantics::analyze_core;

    fn compile(source: &str) -> BytecodeProgram {
        let ast = parse_core(source).expect("parse");
        let semantic = analyze_core(&ast).expect("semantic analysis");
        let ir = apolix_ir::lower(&ast, &semantic).expect("IR lowering");
        lower(&ir).expect("bytecode lowering")
    }

    #[test]
    fn lowers_dot_hello_world() {
        let b = compile(".l \"Hello world\"");
        assert_eq!(b.version, BYTECODE_VERSION);
        assert!(matches!(
            b.main.blocks[0].instructions[0].operation,
            BytecodeOperation::Constant { .. }
        ));
        assert!(matches!(
            b.main.blocks[0].instructions[1].operation,
            BytecodeOperation::Output { .. }
        ));
        assert_eq!(b.main.blocks[0].terminator, Some(BytecodeTerminator::Halt));
    }
    #[test]
    fn lowers_variables_and_arithmetic() {
        let b = compile(
            r#"apolix "P" { main { var score: Int := 2; score <- score + 3; out(score); } }"#,
        );
        assert_eq!(b.main.locals.len(), 1);
        assert!(b.main.blocks[0].instructions.iter().any(|i| matches!(
            i.operation,
            BytecodeOperation::Binary {
                operator: BinaryOperator::Add,
                ..
            }
        )));
    }
    #[test]
    fn lowers_functions_and_calls() {
        let b = compile(
            r#"apolix "P" { main { let result := add(4, 5); out(result); } fn add(a: Int, b: Int) -> Int { return a + b; } }"#,
        );
        assert_eq!(b.functions.len(), 1);
        assert_eq!(b.functions[0].parameters.len(), 2);
        assert!(
            b.main.blocks[0]
                .instructions
                .iter()
                .any(|i| matches!(i.operation, BytecodeOperation::Call { .. }))
        );
    }
    #[test]
    fn lowers_branches_and_loops() {
        let b = compile(
            r#"apolix "P" { main { var n: Int := 2; when n > 0 { out(n); } else { out(0); } loop 2 times { out(n); } while n > 0 { n <- n - 1; } } }"#,
        );
        assert!(b.main.blocks.len() >= 10);
        assert!(
            b.main
                .blocks
                .iter()
                .any(|block| matches!(block.terminator, Some(BytecodeTerminator::Branch { .. })))
        );
    }
    #[test]
    fn rejects_unsupported_versions() {
        let mut b = compile(".l 1");
        b.version += 1;
        assert!(verify(&b).is_err());
    }
    #[test]
    fn null_values_require_apxb_v3() {
        let mut program = compile(r#"apolix "Null" { main { out(null); } }"#);
        program.version = 2;
        let errors = verify(&program).expect_err("Null requires APXB v3");
        assert!(
            errors
                .iter()
                .any(|error| error.message == "Null requires APXB version 0.3 or newer"),
            "unexpected diagnostics: {errors:?}"
        );
    }

    #[test]
    fn rejects_undefined_registers() {
        let mut b = compile(".l 1");
        b.main.blocks[0].instructions.push(BytecodeInstruction {
            operation: BytecodeOperation::Output {
                value: ValueId(999),
            },
            span: b.main.span,
        });
        assert!(verify(&b).is_err());
    }

    #[test]
    fn rejects_register_use_not_dominated_by_its_definition() {
        let mut program = compile(".l 1");
        let span = program.main.span;
        program.main.blocks = vec![
            BytecodeBlock {
                id: BlockId(0),
                instructions: vec![BytecodeInstruction {
                    operation: BytecodeOperation::Constant {
                        destination: ValueId(0),
                        constant: Constant::Bool(true),
                    },
                    span,
                }],
                terminator: Some(BytecodeTerminator::Branch {
                    condition: ValueId(0),
                    then_block: BlockId(1),
                    else_block: BlockId(2),
                }),
            },
            BytecodeBlock {
                id: BlockId(1),
                instructions: vec![BytecodeInstruction {
                    operation: BytecodeOperation::Constant {
                        destination: ValueId(1),
                        constant: Constant::Int(7),
                    },
                    span,
                }],
                terminator: Some(BytecodeTerminator::Jump(BlockId(3))),
            },
            BytecodeBlock {
                id: BlockId(2),
                instructions: vec![BytecodeInstruction {
                    operation: BytecodeOperation::Output { value: ValueId(1) },
                    span,
                }],
                terminator: Some(BytecodeTerminator::Jump(BlockId(3))),
            },
            BytecodeBlock {
                id: BlockId(3),
                instructions: Vec::new(),
                terminator: Some(BytecodeTerminator::Halt),
            },
        ];
        program.main.entry = BlockId(0);
        let errors =
            verify(&program).expect_err("one branch cannot use the other branch's register");
        assert!(
            errors
                .iter()
                .any(|error| error.message.contains("does not dominate"))
        );
    }

    #[test]
    fn accepts_register_defined_in_a_dominating_block() {
        let mut program = compile(".l 1");
        let span = program.main.span;
        program.main.blocks = vec![
            BytecodeBlock {
                id: BlockId(0),
                instructions: vec![
                    BytecodeInstruction {
                        operation: BytecodeOperation::Constant {
                            destination: ValueId(0),
                            constant: Constant::Bool(true),
                        },
                        span,
                    },
                    BytecodeInstruction {
                        operation: BytecodeOperation::Constant {
                            destination: ValueId(1),
                            constant: Constant::Int(7),
                        },
                        span,
                    },
                ],
                terminator: Some(BytecodeTerminator::Branch {
                    condition: ValueId(0),
                    then_block: BlockId(1),
                    else_block: BlockId(2),
                }),
            },
            BytecodeBlock {
                id: BlockId(1),
                instructions: Vec::new(),
                terminator: Some(BytecodeTerminator::Jump(BlockId(3))),
            },
            BytecodeBlock {
                id: BlockId(2),
                instructions: Vec::new(),
                terminator: Some(BytecodeTerminator::Jump(BlockId(3))),
            },
            BytecodeBlock {
                id: BlockId(3),
                instructions: vec![BytecodeInstruction {
                    operation: BytecodeOperation::Output { value: ValueId(1) },
                    span,
                }],
                terminator: Some(BytecodeTerminator::Halt),
            },
        ];
        program.main.entry = BlockId(0);
        assert!(verify(&program).is_ok());
    }

    #[test]
    fn rejects_register_ids_above_the_vm_allocation_limit() {
        let mut program = compile(".l 1");
        let span = program.main.span;
        program.main.blocks[0]
            .instructions
            .push(BytecodeInstruction {
                operation: BytecodeOperation::Output {
                    value: ValueId(MAX_REGISTERS_PER_FUNCTION),
                },
                span,
            });
        let errors = verify(&program).expect_err("oversized register IDs must be rejected");
        assert!(
            errors
                .iter()
                .any(|error| error.message.contains("register identifier exceeds limit"))
        );
    }
}

#[cfg(test)]
mod internal_error_tests {
    use super::{
        BYTECODE_VERSION, BytecodeBlock, BytecodeFunction, BytecodeProgram, BytecodeTerminator,
        require_result, verify,
    };
    use apolix_ir::{BlockId, FunctionId, IrType, ValueId};
    use apolix_lexer::Span;

    #[test]
    fn missing_result_register_is_an_error_not_a_panic() {
        assert!(require_result(None, "load").unwrap_err().contains("load"));
        assert_eq!(require_result(Some(ValueId(3)), "load"), Ok(ValueId(3)));
    }

    #[test]
    fn verifies_large_control_flow_graphs_without_quadratic_dominator_storage() {
        let span = Span {
            start: 0,
            end: 0,
            line: 1,
            column: 1,
            end_line: 1,
            end_column: 1,
        };
        let block_count = 10_000u32;
        let blocks = (0..block_count)
            .map(|index| BytecodeBlock {
                id: BlockId(index),
                instructions: Vec::new(),
                terminator: Some(if index + 1 == block_count {
                    BytecodeTerminator::Halt
                } else {
                    BytecodeTerminator::Jump(BlockId(index + 1))
                }),
            })
            .collect();
        let program = BytecodeProgram {
            version: BYTECODE_VERSION,
            name: "large-cfg".to_owned(),
            functions: Vec::new(),
            main: BytecodeFunction {
                id: FunctionId(0),
                name: "__apolix_main".to_owned(),
                parameters: Vec::new(),
                return_type: IrType::Unit,
                locals: Vec::new(),
                blocks,
                entry: BlockId(0),
                span,
            },
        };

        verify(&program).expect("large but bounded CFG should verify");
    }
}

mod format;
pub use format::{decode, encode, read_file, write_file};
