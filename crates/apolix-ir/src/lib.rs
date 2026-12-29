//! Typed, control-flow-aware intermediate representation for Apolix.
//!
//! Lowering is deliberately separate from parsing and semantic analysis. Call
//! \`lower\` only after \`analyze_core\` succeeds. The IR uses typed virtual
//! registers, explicit local slots, basic blocks, and explicit terminators.

use apolix_ast::{
    CoreBinaryOperator as AstBinary, CoreExpression, CoreProgram, CoreStatement, CoreTypeName,
    CoreUnaryOperator as AstUnary,
};
use apolix_lexer::Span;
use apolix_semantics::CoreSemanticModel;
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FunctionId(pub u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockId(pub u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ValueId(pub u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LocalId(pub u32);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum IrType {
    Text,
    Int,
    Real,
    Bool,
    Byte,
    Unit,
    Null,
}

impl From<&CoreTypeName> for IrType {
    fn from(value: &CoreTypeName) -> Self {
        match value {
            CoreTypeName::Text => Self::Text,
            CoreTypeName::Int => Self::Int,
            CoreTypeName::Real => Self::Real,
            CoreTypeName::Bool => Self::Bool,
            CoreTypeName::Byte => Self::Byte,
            CoreTypeName::Null => Self::Null,
            CoreTypeName::Unit | CoreTypeName::Named(_) => Self::Unit,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrProgram {
    pub name: String,
    pub functions: Vec<IrFunction>,
    pub main: IrFunction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrParameter {
    pub name: String,
    pub local: LocalId,
    pub ty: IrType,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrLocal {
    pub id: LocalId,
    pub name: String,
    pub ty: IrType,
    pub mutable: bool,
    pub parameter: bool,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrFunction {
    pub id: FunctionId,
    pub name: String,
    pub parameters: Vec<IrParameter>,
    pub return_type: IrType,
    pub locals: Vec<IrLocal>,
    pub blocks: Vec<BasicBlock>,
    pub entry: BlockId,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BasicBlock {
    pub id: BlockId,
    pub instructions: Vec<Instruction>,
    pub terminator: Option<Terminator>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    pub result: Option<ValueId>,
    pub kind: InstructionKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstructionKind {
    Constant(Constant),
    LoadLocal(LocalId),
    StoreLocal {
        local: LocalId,
        value: ValueId,
    },
    Unary {
        operator: UnaryOperator,
        operand: ValueId,
    },
    Binary {
        operator: BinaryOperator,
        left: ValueId,
        right: ValueId,
    },
    Call {
        function: FunctionId,
        arguments: Vec<ValueId>,
    },
    Output(ValueId),
    /// Converts a scalar value to its Text representation.
    ToText(ValueId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constant {
    Int(i64),
    Real(String),
    Text(String),
    Bool(bool),
    Null,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOperator {
    Positive,
    Negative,
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    And,
    Or,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Terminator {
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
pub struct IrError {
    pub message: String,
    pub span: Span,
}

impl fmt::Display for IrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}: {}",
            self.span.line, self.span.column, self.message
        )
    }
}
impl std::error::Error for IrError {}

/// Lower a semantically valid CoreProgram into typed control-flow IR.
///
/// The semantic model is required as proof that name/type checks succeeded
/// and supplies the authoritative function signatures.
pub fn lower(
    program: &CoreProgram,
    semantic: &CoreSemanticModel,
) -> Result<IrProgram, Vec<IrError>> {
    let mut lowerer = ProgramLowerer::new(program, semantic);
    lowerer.lower_program(program)
}

/// Validate structural IR invariants before a backend consumes the program.
pub fn validate(program: &IrProgram) -> Result<(), Vec<IrError>> {
    let mut errors = Vec::new();
    for function in program
        .functions
        .iter()
        .chain(std::iter::once(&program.main))
    {
        let block_ids: std::collections::HashSet<_> =
            function.blocks.iter().map(|block| block.id).collect();
        if !block_ids.contains(&function.entry) {
            errors.push(IrError {
                message: format!("function '{}' has a missing entry block", function.name),
                span: function.span,
            });
        }
        for block in &function.blocks {
            let Some(terminator) = block.terminator.as_ref() else {
                errors.push(IrError {
                    message: format!(
                        "block {} in '{}' has no terminator",
                        block.id.0, function.name
                    ),
                    span: function.span,
                });
                continue;
            };
            let targets: Vec<BlockId> = match terminator {
                Terminator::Jump(target) => vec![*target],
                Terminator::Branch {
                    then_block,
                    else_block,
                    ..
                } => vec![*then_block, *else_block],
                Terminator::Return(_) | Terminator::Halt | Terminator::Unreachable => Vec::new(),
            };
            for target in targets {
                if !block_ids.contains(&target) {
                    errors.push(IrError {
                        message: format!(
                            "block {} in '{}' targets missing block {}",
                            block.id.0, function.name, target.0
                        ),
                        span: function.span,
                    });
                }
            }
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

struct ProgramLowerer<'a> {
    semantic: &'a CoreSemanticModel,
    function_ids: HashMap<String, FunctionId>,
    errors: Vec<IrError>,
}

impl<'a> ProgramLowerer<'a> {
    fn new(program: &CoreProgram, semantic: &'a CoreSemanticModel) -> Self {
        let mut function_ids = HashMap::new();
        for (index, function) in program.functions.iter().enumerate() {
            function_ids.insert(function.name.clone(), FunctionId(index as u32));
        }
        Self {
            semantic,
            function_ids,
            errors: Vec::new(),
        }
    }

    fn lower_program(&mut self, program: &CoreProgram) -> Result<IrProgram, Vec<IrError>> {
        let mut functions = Vec::with_capacity(program.functions.len());
        for (index, function) in program.functions.iter().enumerate() {
            let mut builder = FunctionBuilder::new(
                FunctionId(index as u32),
                function.name.clone(),
                function.return_type.clone(),
                function.span,
                self.semantic,
                &self.function_ids,
            );
            builder.lower_parameters(&function.parameters);
            builder.lower_statements(&function.body);
            builder.finish_function();
            self.errors.append(&mut builder.errors);
            functions.push(builder.finish());
        }

        let main_span = program.span;
        let mut main = FunctionBuilder::new(
            FunctionId(program.functions.len() as u32),
            "__apolix_main".to_owned(),
            CoreTypeName::Unit,
            main_span,
            self.semantic,
            &self.function_ids,
        );
        main.lower_statements(&program.main);
        main.finish_main();
        self.errors.append(&mut main.errors);
        let ir = IrProgram {
            name: program.name.clone(),
            functions,
            main: main.finish(),
        };
        if !self.errors.is_empty() {
            return Err(std::mem::take(&mut self.errors));
        }
        validate(&ir)?;
        Ok(ir)
    }
}

#[derive(Clone)]
struct Binding {
    local: LocalId,
    ty: IrType,
}

struct FunctionBuilder<'a> {
    id: FunctionId,
    name: String,
    return_type: IrType,
    span: Span,
    semantic: &'a CoreSemanticModel,
    function_ids: &'a HashMap<String, FunctionId>,
    locals: Vec<IrLocal>,
    parameters: Vec<IrParameter>,
    scopes: Vec<HashMap<String, Binding>>,
    blocks: Vec<BasicBlock>,
    current: BlockId,
    next_value: u32,
    errors: Vec<IrError>,
}

impl<'a> FunctionBuilder<'a> {
    fn new(
        id: FunctionId,
        name: String,
        return_type: CoreTypeName,
        span: Span,
        semantic: &'a CoreSemanticModel,
        function_ids: &'a HashMap<String, FunctionId>,
    ) -> Self {
        Self {
            id,
            name,
            return_type: IrType::from(&return_type),
            span,
            semantic,
            function_ids,
            locals: Vec::new(),
            parameters: Vec::new(),
            scopes: vec![HashMap::new()],
            blocks: vec![BasicBlock {
                id: BlockId(0),
                instructions: Vec::new(),
                terminator: None,
            }],
            current: BlockId(0),
            next_value: 0,
            errors: Vec::new(),
        }
    }

    fn lower_parameters(&mut self, parameters: &[apolix_ast::CoreParameter]) {
        for parameter in parameters {
            let ty = IrType::from(&parameter.ty);
            let local = self.add_local(&parameter.name, ty.clone(), false, true, parameter.span);
            self.parameters.push(IrParameter {
                name: parameter.name.clone(),
                local,
                ty,
                span: parameter.span,
            });
        }
    }

    fn finish_function(&mut self) {
        if self.current_block().terminator.is_none() {
            if self.return_type == IrType::Unit {
                self.terminate(Terminator::Return(None));
            } else {
                self.error(
                    self.span,
                    "non-Unit function reached IR lowering without a return",
                );
                self.terminate(Terminator::Return(None));
            }
        }
    }

    fn finish_main(&mut self) {
        if self.current_block().terminator.is_none() {
            self.terminate(Terminator::Halt);
        }
    }

    fn finish(self) -> IrFunction {
        IrFunction {
            id: self.id,
            name: self.name,
            parameters: self.parameters,
            return_type: self.return_type,
            locals: self.locals,
            blocks: self.blocks,
            entry: BlockId(0),
            span: self.span,
        }
    }

    fn current_block(&self) -> &BasicBlock {
        &self.blocks[self.current.0 as usize]
    }

    fn current_block_mut(&mut self) -> &mut BasicBlock {
        &mut self.blocks[self.current.0 as usize]
    }

    fn new_block(&mut self) -> BlockId {
        let id = BlockId(self.blocks.len() as u32);
        self.blocks.push(BasicBlock {
            id,
            instructions: Vec::new(),
            terminator: None,
        });
        id
    }

    fn switch_to(&mut self, block: BlockId) {
        self.current = block;
    }

    fn terminate(&mut self, terminator: Terminator) {
        if self.current_block().terminator.is_none() {
            self.current_block_mut().terminator = Some(terminator);
        }
    }

    fn emit(
        &mut self,
        kind: InstructionKind,
        result_type: Option<IrType>,
        span: Span,
    ) -> Option<ValueId> {
        if self.current_block().terminator.is_some() {
            return None;
        }
        let result = result_type.map(|_| {
            let value = ValueId(self.next_value);
            self.next_value += 1;
            value
        });
        self.current_block_mut()
            .instructions
            .push(Instruction { result, kind, span });
        result
    }

    fn constant(&mut self, constant: Constant, ty: IrType, span: Span) -> ValueId {
        self.emit(InstructionKind::Constant(constant), Some(ty), span)
            .unwrap_or_else(|| self.missing_value(span, "constant"))
    }

    fn add_local(
        &mut self,
        name: &str,
        ty: IrType,
        mutable: bool,
        parameter: bool,
        span: Span,
    ) -> LocalId {
        let id = LocalId(self.locals.len() as u32);
        self.locals.push(IrLocal {
            id,
            name: name.to_owned(),
            ty: ty.clone(),
            mutable,
            parameter,
            span,
        });
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_owned(), Binding { local: id, ty });
        }
        id
    }

    fn lookup(&self, name: &str) -> Option<Binding> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name).cloned())
    }

    fn lower_statements(&mut self, statements: &[CoreStatement]) {
        for statement in statements {
            if self.current_block().terminator.is_some() {
                break;
            }
            self.lower_statement(statement);
        }
    }

    fn lower_statement(&mut self, statement: &CoreStatement) {
        match statement {
            CoreStatement::Let {
                name,
                ty,
                value,
                span,
            }
            | CoreStatement::Var {
                name,
                ty,
                value,
                span,
            } => {
                let mutable = matches!(statement, CoreStatement::Var { .. });
                if let Some((value_id, inferred)) = self.lower_expression(value) {
                    let declared = ty.as_ref().map(IrType::from).unwrap_or(inferred);
                    let local = self.add_local(name, declared, mutable, false, *span);
                    self.emit(
                        InstructionKind::StoreLocal {
                            local,
                            value: value_id,
                        },
                        None,
                        *span,
                    );
                }
            }
            CoreStatement::Assign { name, value, span } => {
                if let Some(binding) = self.lookup(name) {
                    if let Some((value_id, _)) = self.lower_expression(value) {
                        self.emit(
                            InstructionKind::StoreLocal {
                                local: binding.local,
                                value: value_id,
                            },
                            None,
                            *span,
                        );
                    }
                } else {
                    self.error(*span, format!("cannot lower unresolved variable '{name}'"));
                }
            }
            CoreStatement::Expression { value, .. } => {
                if let CoreExpression::Call {
                    callee,
                    arguments,
                    span,
                } = value
                {
                    self.lower_call(callee, arguments, *span);
                }
            }
            CoreStatement::Out { value, span } => {
                if let Some((value_id, _)) = self.lower_expression(value) {
                    self.emit(InstructionKind::Output(value_id), None, *span);
                }
            }
            CoreStatement::Return { value, span } => {
                let result = value
                    .as_ref()
                    .and_then(|expr| self.lower_expression(expr).map(|pair| pair.0));
                self.terminate(Terminator::Return(result));
                if value.is_none() && self.return_type != IrType::Unit {
                    self.error(*span, "missing value in non-Unit return");
                }
            }
            CoreStatement::When {
                condition,
                then_branch,
                else_branch,
                span,
            } => {
                self.lower_when(condition, then_branch, else_branch, *span);
            }
            CoreStatement::Loop { count, body, span } => {
                self.lower_loop(count, body, *span);
            }
            CoreStatement::While {
                condition,
                body,
                span,
            } => {
                self.lower_while(condition, body, *span);
            }
        }
    }

    fn lower_when(
        &mut self,
        condition: &CoreExpression,
        then_branch: &[CoreStatement],
        else_branch: &[CoreStatement],
        span: Span,
    ) {
        let Some((condition_value, condition_type)) = self.lower_expression(condition) else {
            return;
        };
        if condition_type != IrType::Bool {
            self.error(condition.span(), "IR branch condition is not Bool");
            return;
        }
        let then_block = self.new_block();
        let else_block = self.new_block();
        let join_block = self.new_block();
        self.terminate(Terminator::Branch {
            condition: condition_value,
            then_block,
            else_block,
        });

        self.switch_to(then_block);
        self.scopes.push(HashMap::new());
        self.lower_statements(then_branch);
        self.scopes.pop();
        let then_reaches_join = self.current_block().terminator.is_none();
        if then_reaches_join {
            self.terminate(Terminator::Jump(join_block));
        }

        self.switch_to(else_block);
        self.scopes.push(HashMap::new());
        self.lower_statements(else_branch);
        self.scopes.pop();
        let else_reaches_join = self.current_block().terminator.is_none();
        if else_reaches_join {
            self.terminate(Terminator::Jump(join_block));
        }

        if then_reaches_join || else_reaches_join {
            self.switch_to(join_block);
        } else {
            self.switch_to(join_block);
            self.terminate(Terminator::Unreachable);
            self.switch_to(else_block);
        }
        let _ = span;
    }

    fn lower_while(&mut self, condition: &CoreExpression, body: &[CoreStatement], _span: Span) {
        let condition_block = self.new_block();
        let body_block = self.new_block();
        let exit_block = self.new_block();
        self.terminate(Terminator::Jump(condition_block));

        self.switch_to(condition_block);
        if let Some((condition_value, condition_type)) = self.lower_expression(condition) {
            if condition_type == IrType::Bool {
                self.terminate(Terminator::Branch {
                    condition: condition_value,
                    then_block: body_block,
                    else_block: exit_block,
                });
            } else {
                self.error(condition.span(), "IR while condition is not Bool");
                self.terminate(Terminator::Jump(exit_block));
            }
        } else {
            self.terminate(Terminator::Jump(exit_block));
        }

        self.switch_to(body_block);
        self.scopes.push(HashMap::new());
        self.lower_statements(body);
        self.scopes.pop();
        if self.current_block().terminator.is_none() {
            self.terminate(Terminator::Jump(condition_block));
        }
        self.switch_to(exit_block);
    }

    fn lower_loop(&mut self, count: &CoreExpression, body: &[CoreStatement], span: Span) {
        let Some((initial_count, count_type)) = self.lower_expression(count) else {
            return;
        };
        if count_type != IrType::Int {
            self.error(count.span(), "IR repeat count is not Int");
            return;
        }
        let hidden_name = format!("$repeat_counter_{}", self.locals.len());
        let counter = self.add_local(&hidden_name, IrType::Int, true, false, span);
        self.emit(
            InstructionKind::StoreLocal {
                local: counter,
                value: initial_count,
            },
            None,
            span,
        );

        let condition_block = self.new_block();
        let body_block = self.new_block();
        let step_block = self.new_block();
        let exit_block = self.new_block();
        self.terminate(Terminator::Jump(condition_block));

        self.switch_to(condition_block);
        let current = self
            .emit(InstructionKind::LoadLocal(counter), Some(IrType::Int), span)
            .unwrap_or_else(|| self.missing_value(span, "load"));
        let zero = self.constant(Constant::Int(0), IrType::Int, span);
        let test = self
            .emit(
                InstructionKind::Binary {
                    operator: BinaryOperator::Greater,
                    left: current,
                    right: zero,
                },
                Some(IrType::Bool),
                span,
            )
            .unwrap_or_else(|| self.missing_value(span, "comparison"));
        self.terminate(Terminator::Branch {
            condition: test,
            then_block: body_block,
            else_block: exit_block,
        });

        self.switch_to(body_block);
        self.scopes.push(HashMap::new());
        self.lower_statements(body);
        self.scopes.pop();
        if self.current_block().terminator.is_none() {
            self.terminate(Terminator::Jump(step_block));
        }

        self.switch_to(step_block);
        let current = self
            .emit(InstructionKind::LoadLocal(counter), Some(IrType::Int), span)
            .unwrap_or_else(|| self.missing_value(span, "load"));
        let one = self.constant(Constant::Int(1), IrType::Int, span);
        let next = self
            .emit(
                InstructionKind::Binary {
                    operator: BinaryOperator::Subtract,
                    left: current,
                    right: one,
                },
                Some(IrType::Int),
                span,
            )
            .unwrap_or_else(|| self.missing_value(span, "decrement"));
        self.emit(
            InstructionKind::StoreLocal {
                local: counter,
                value: next,
            },
            None,
            span,
        );
        self.terminate(Terminator::Jump(condition_block));
        self.switch_to(exit_block);
    }

    /// Lowers a named call. Unit results are discarded by expression statements.
    fn lower_call(
        &mut self,
        callee: &CoreExpression,
        arguments: &[CoreExpression],
        span: Span,
    ) -> Option<(Option<ValueId>, IrType)> {
        let CoreExpression::Identifier(name, _) = callee else {
            self.error(span, "only named function calls can be lowered");
            return None;
        };
        if name == apolix_semantics::BUILTIN_TO_TEXT && !self.function_ids.contains_key(name) {
            let [argument] = arguments else {
                self.error(span, "'to_text' expects exactly 1 argument");
                return None;
            };
            let (value, _) = self.lower_expression(argument)?;
            let result = self.emit(InstructionKind::ToText(value), Some(IrType::Text), span);
            return result.map(|value| (Some(value), IrType::Text));
        }
        let Some(function) = self.function_ids.get(name).copied() else {
            self.error(span, format!("cannot lower unresolved function '{name}'"));
            return None;
        };
        let Some(signature) = self.semantic.functions.get(name) else {
            self.error(
                span,
                format!("missing semantic signature for function '{name}'"),
            );
            return None;
        };
        let result_type = IrType::from(&signature.return_type);
        let mut values = Vec::with_capacity(arguments.len());
        for argument in arguments {
            let (value, argument_type) = self.lower_expression(argument)?;
            if argument_type == IrType::Unit {
                self.error(
                    argument.span(),
                    "a Unit call cannot be used as an argument value",
                );
                return None;
            }
            values.push(value);
        }
        let result = self.emit(
            InstructionKind::Call {
                function,
                arguments: values,
            },
            (result_type != IrType::Unit).then_some(result_type.clone()),
            span,
        );
        Some((result, result_type))
    }

    fn lower_expression(&mut self, expression: &CoreExpression) -> Option<(ValueId, IrType)> {
        match expression {
            CoreExpression::Integer(raw, span) => {
                let Some(value) = raw.parse::<i64>().ok() else {
                    self.error(
                        *span,
                        "integer literal is outside the supported 64-bit IR range",
                    );
                    return None;
                };
                Some((
                    self.constant(Constant::Int(value), IrType::Int, *span),
                    IrType::Int,
                ))
            }
            CoreExpression::Real(raw, span) => Some((
                self.constant(Constant::Real(raw.clone()), IrType::Real, *span),
                IrType::Real,
            )),
            CoreExpression::Text(value, span) => Some((
                self.constant(Constant::Text(value.clone()), IrType::Text, *span),
                IrType::Text,
            )),
            CoreExpression::Bool(value, span) => Some((
                self.constant(Constant::Bool(*value), IrType::Bool, *span),
                IrType::Bool,
            )),
            CoreExpression::Null(span) => Some((
                self.constant(Constant::Null, IrType::Null, *span),
                IrType::Null,
            )),
            CoreExpression::Identifier(name, span) => {
                let Some(binding) = self.lookup(name) else {
                    self.error(*span, format!("cannot lower unresolved variable '{name}'"));
                    return None;
                };
                let value = self.emit(
                    InstructionKind::LoadLocal(binding.local),
                    Some(binding.ty.clone()),
                    *span,
                )?;
                Some((value, binding.ty))
            }
            CoreExpression::Group { expression, .. } => self.lower_expression(expression),
            CoreExpression::Unary {
                operator,
                operand,
                span,
            } => {
                let (operand, ty) = self.lower_expression(operand)?;
                let operator = match operator {
                    AstUnary::Positive => UnaryOperator::Positive,
                    AstUnary::Negative => UnaryOperator::Negative,
                    AstUnary::Not => UnaryOperator::Not,
                };
                let result_type = if operator == UnaryOperator::Not {
                    IrType::Bool
                } else {
                    ty
                };
                let result = self.emit(
                    InstructionKind::Unary { operator, operand },
                    Some(result_type.clone()),
                    *span,
                )?;
                Some((result, result_type))
            }
            CoreExpression::Binary {
                left,
                operator,
                right,
                span,
            } => {
                let (left_value, left_type) = self.lower_expression(left)?;
                let (right_value, right_type) = self.lower_expression(right)?;
                let operator = map_binary(operator);
                let result_type = match operator {
                    BinaryOperator::Equal
                    | BinaryOperator::NotEqual
                    | BinaryOperator::Less
                    | BinaryOperator::LessEqual
                    | BinaryOperator::Greater
                    | BinaryOperator::GreaterEqual
                    | BinaryOperator::And
                    | BinaryOperator::Or => IrType::Bool,
                    BinaryOperator::Add if left_type == IrType::Text => IrType::Text,
                    _ if left_type == IrType::Real || right_type == IrType::Real => IrType::Real,
                    _ => IrType::Int,
                };
                let result = self.emit(
                    InstructionKind::Binary {
                        operator,
                        left: left_value,
                        right: right_value,
                    },
                    Some(result_type.clone()),
                    *span,
                )?;
                Some((result, result_type))
            }
            CoreExpression::Call {
                callee,
                arguments,
                span,
            } => {
                let (value, result_type) = self.lower_call(callee, arguments, *span)?;
                match value {
                    Some(value) => Some((value, result_type)),
                    None if result_type == IrType::Unit => {
                        self.error(
                            *span,
                            "a Unit-returning call cannot be used where a value is required",
                        );
                        None
                    }
                    None => None,
                }
            }
        }
    }

    fn error(&mut self, span: Span, message: impl Into<String>) {
        self.errors.push(IrError {
            message: message.into(),
            span,
        });
    }

    /// Records an internal lowering error instead of panicking. The placeholder
    /// value is never used because `lower` returns the recorded errors.
    fn missing_value(&mut self, span: Span, what: &str) -> ValueId {
        self.error(
            span,
            format!("internal compiler error: {what} was not emitted into an open block"),
        );
        ValueId(0)
    }
}

fn map_binary(operator: &AstBinary) -> BinaryOperator {
    match operator {
        AstBinary::Add => BinaryOperator::Add,
        AstBinary::Subtract => BinaryOperator::Subtract,
        AstBinary::Multiply => BinaryOperator::Multiply,
        AstBinary::Divide => BinaryOperator::Divide,
        AstBinary::Remainder => BinaryOperator::Remainder,
        AstBinary::Equal => BinaryOperator::Equal,
        AstBinary::NotEqual => BinaryOperator::NotEqual,
        AstBinary::Less => BinaryOperator::Less,
        AstBinary::LessEqual => BinaryOperator::LessEqual,
        AstBinary::Greater => BinaryOperator::Greater,
        AstBinary::GreaterEqual => BinaryOperator::GreaterEqual,
        AstBinary::And => BinaryOperator::And,
        AstBinary::Or => BinaryOperator::Or,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use apolix_parser::parse_core;
    use apolix_semantics::analyze_core;

    fn compile_ir(source: &str) -> IrProgram {
        let ast = parse_core(source).expect("source parses");
        let semantic = analyze_core(&ast).expect("source passes semantic analysis");
        let ir = lower(&ast, &semantic).expect("source lowers to IR");
        validate(&ir).expect("IR validates");
        ir
    }

    #[test]
    fn lowers_dot_hello_world_to_output_and_halt() {
        let ir = compile_ir(".l \"Hello world\"");
        assert_eq!(ir.main.blocks[0].instructions.len(), 2);
        assert!(matches!(
            ir.main.blocks[0].instructions[1].kind,
            InstructionKind::Output(_)
        ));
        assert_eq!(ir.main.blocks[0].terminator, Some(Terminator::Halt));
    }

    #[test]
    fn lowers_variables_and_assignment_to_local_slots() {
        let ir = compile_ir(
            r#"apolix "P" { main { var score: Int := 2; score <- score + 3; out(score); } }"#,
        );
        assert_eq!(ir.main.locals.len(), 1);
        assert!(
            ir.main.blocks[0]
                .instructions
                .iter()
                .any(|item| matches!(&item.kind, InstructionKind::StoreLocal { .. }))
        );
    }

    #[test]
    fn lowers_functions_and_calls_with_typed_results() {
        let ir = compile_ir(
            r#"apolix "P" { main { let result := add(2, 3); out(result); } fn add(a: Int, b: Int) -> Int { return a + b; } }"#,
        );
        assert_eq!(ir.functions.len(), 1);
        assert_eq!(ir.functions[0].parameters.len(), 2);
        assert!(
            ir.main.blocks[0]
                .instructions
                .iter()
                .any(|item| matches!(&item.kind, InstructionKind::Call { .. }))
        );
    }

    #[test]
    fn lowers_branches_and_both_loop_forms_into_basic_blocks() {
        let ir = compile_ir(
            r#"apolix "P" { main { var n: Int := 2; when n > 0 { out(n); } else { out(0); } loop 2 times { out(n); } while n > 0 { n <- n - 1; } } }"#,
        );
        assert!(ir.main.blocks.len() >= 10);
        assert!(
            ir.main
                .blocks
                .iter()
                .any(|block| matches!(&block.terminator, Some(Terminator::Branch { .. })))
        );
        assert!(
            ir.main
                .blocks
                .iter()
                .any(|block| matches!(&block.terminator, Some(Terminator::Jump(_))))
        );
    }

    #[test]
    fn preserves_functions_that_return_from_both_branches() {
        let ir = compile_ir(
            r#"apolix "P" { fn choose(flag: Bool) -> Int { when flag { return 1; } else { return 2; } } main {} }"#,
        );
        assert!(
            ir.functions[0]
                .blocks
                .iter()
                .any(|block| { block.terminator == Some(Terminator::Unreachable) })
        );
    }

    #[test]
    fn rejects_semantically_invalid_program_before_lowering() {
        let ast = parse_core(".l missing").expect("source parses");
        let semantic_errors = analyze_core(&ast).unwrap_err();
        assert!(!semantic_errors.is_empty());
    }

    #[test]
    fn validator_detects_missing_terminators_and_targets() {
        let span = Span {
            start: 0,
            end: 0,
            line: 1,
            column: 1,
            end_line: 1,
            end_column: 1,
        };
        let broken = IrProgram {
            name: "broken".to_owned(),
            functions: Vec::new(),
            main: IrFunction {
                id: FunctionId(0),
                name: "main".to_owned(),
                parameters: Vec::new(),
                return_type: IrType::Unit,
                locals: Vec::new(),
                blocks: vec![BasicBlock {
                    id: BlockId(0),
                    instructions: Vec::new(),
                    terminator: Some(Terminator::Jump(BlockId(9))),
                }],
                entry: BlockId(0),
                span,
            },
        };
        assert!(validate(&broken).is_err());
    }
}
