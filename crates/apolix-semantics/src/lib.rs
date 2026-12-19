//! Static semantic analysis for Apolix.
//!
//! This pass checks lexical scope, declarations, function calls, return values,
//! and the types of expressions. It deliberately does not execute programs.

use apolix_ast::{BinaryOperator as B, Expression as E, Program, Statement as S, TypeName as T, UnaryOperator as U};
use apolix_lexer::Span;
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticError { pub message: String, pub span: Span }
impl fmt::Display for SemanticError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}", self.span.line, self.span.column, self.message)
    }
}
impl std::error::Error for SemanticError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionSignature { pub parameters: Vec<T>, pub return_type: T }

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SemanticModel {
    pub functions: HashMap<String, FunctionSignature>,
    pub global_variables: HashMap<String, T>,
}

/// Analyze a parsed program. A successful result means the supported static
/// checks passed; it is not a guarantee that runtime execution will succeed.
pub fn analyze(program: &Program) -> Result<SemanticModel, Vec<SemanticError>> {
    Analyzer::new().run(program)
}

struct Variable { ty: T, mutable: bool }
struct Analyzer {
    scopes: Vec<HashMap<String, Variable>>,
    functions: HashMap<String, FunctionSignature>,
    errors: Vec<SemanticError>,
    current_return: Option<T>,
    loop_depth: usize,
}
impl Analyzer {
    fn new() -> Self {
        Self { scopes: vec![HashMap::new()], functions: HashMap::new(),
            errors: Vec::new(), current_return: None, loop_depth: 0 }
    }
    fn run(mut self, program: &Program) -> Result<SemanticModel, Vec<SemanticError>> {
        // Register function signatures first so functions can call later functions.
        for statement in &program.statements {
            if let S::Function { name, parameters, return_type, span, .. } = statement {
                if self.functions.contains_key(name) {
                    self.error(*span, format!("function '{name}' is already declared"));
                } else {
                    self.functions.insert(name.clone(), FunctionSignature {
                        parameters: parameters.iter().map(|p| p.ty.clone()).collect(),
                        return_type: return_type.clone(),
                    });
                }
            }
        }
        for statement in &program.statements { self.statement(statement); }
        let globals = self.scopes[0].iter().map(|(n,v)|(n.clone(),v.ty.clone())).collect();
        if self.errors.is_empty() {
            Ok(SemanticModel { functions: self.functions, global_variables: globals })
        } else { Err(self.errors) }
    }
    fn error(&mut self, span: Span, message: impl Into<String>) {
        self.errors.push(SemanticError { message: message.into(), span });
    }
    fn push_scope(&mut self) { self.scopes.push(HashMap::new()); }
    fn pop_scope(&mut self) { if self.scopes.len() > 1 { self.scopes.pop(); } }
    fn declare(&mut self, name: &str, ty: T, span: Span, mutable: bool) {
        let scope = self.scopes.last_mut().expect("global scope always exists");
        if scope.contains_key(name) {
            self.error(span, format!("'{name}' is already declared in this scope"));
        } else { scope.insert(name.to_owned(), Variable { ty, mutable }); }
    }
    fn lookup(&self, name: &str) -> Option<&Variable> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name))
    }
    fn statement(&mut self, statement: &S) {
        match statement {
            S::Define { name, ty, value, .. } => {
                if let Some(value) = value {
                    if let Some(actual) = self.expression(value) {
                        self.require_compatible(ty, &actual, value.span(), "initializer");
                    }
                }
                self.declare(name, ty.clone(), value.as_ref().map(E::span).unwrap_or_else(|| self.fallback_span()), true);
            }
            S::Change { name, value, span } => {
                let actual = self.expression(value);
                match self.lookup(name) {
                    None => self.error(*span, format!("undefined variable '{name}'")),
                    Some(variable) if !variable.mutable => self.error(*span, format!("'{name}' cannot be changed")),
                    Some(variable) => {
                        let expected = variable.ty.clone();
                        if let Some(actual) = actual { self.require_compatible(&expected, &actual, value.span(), "assignment"); }
                    }
                }
            }
            S::Display { value, .. } => { self.expression(value); }
            S::Give { value, span } => {
                match self.current_return.clone() {
                    None => self.error(*span, "'give' can only be used inside a function"),
                    Some(expected) => match value {
                        Some(expr) => if let Some(actual)=self.expression(expr) { self.require_compatible(&expected,&actual,expr.span(),"return value"); },
                        None if expected != T::Unit => self.error(*span, "a value must be returned from this function"),
                        None => {}
                    }
                }
            }
            S::When { condition, then_branch, otherwise_branch, .. } => {
                if let Some(actual)=self.expression(condition) { self.require_compatible(&T::Boolean,&actual,condition.span(),"when condition"); }
                self.push_scope(); for s in then_branch { self.statement(s); } self.pop_scope();
                self.push_scope(); for s in otherwise_branch { self.statement(s); } self.pop_scope();
            }
            S::Repeat { count, body, .. } => {
                if let Some(actual)=self.expression(count) { self.require_compatible(&T::Integer,&actual,count.span(),"repeat count"); }
                self.loop_depth+=1; self.push_scope(); for s in body { self.statement(s); } self.pop_scope(); self.loop_depth-=1;
            }
            S::While { condition, body, .. } => {
                if let Some(actual)=self.expression(condition) { self.require_compatible(&T::Boolean,&actual,condition.span(),"while condition"); }
                self.loop_depth+=1; self.push_scope(); for s in body { self.statement(s); } self.pop_scope(); self.loop_depth-=1;
            }
            S::Function { name, parameters, return_type, body, span } => {
                self.push_scope();
                let previous = self.current_return.replace(return_type.clone());
                for parameter in parameters {
                    self.declare(&parameter.name,parameter.ty.clone(),parameter.span,true);
                }
                for s in body { self.statement(s); }
                self.current_return=previous;
                self.pop_scope();
                let _ = (name, span);
            }
        }
    }
    fn expression(&mut self, expression: &E) -> Option<T> {
        match expression {
            E::Integer(_,_) => Some(T::Integer),
            E::Decimal(_,_) => Some(T::Decimal),
            E::Text(_,_) => Some(T::Text),
            E::Boolean(_,_) => Some(T::Boolean),
            E::Null(_) => None,
            E::Identifier(name,span) => match self.lookup(name) {
                Some(v)=>Some(v.ty.clone()),
                None=>{self.error(*span,format!("undefined variable '{name}'"));None}
            },
            E::Group{expression,..} => self.expression(expression),
            E::Unary{operator,operand,span} => {
                let ty=self.expression(operand)?;
                match operator {
                    U::Positive|U::Negative if is_numeric(&ty)=>Some(ty),
                    U::Not if ty==T::Boolean=>Some(T::Boolean),
                    U::Positive|U::Negative=>{self.error(*span,"unary arithmetic requires a numeric operand");None},
                    U::Not=>{self.error(*span,"'not' requires a boolean operand");None}
                }
            }
            E::Binary{left,operator,right,span} => {
                let l=self.expression(left); let r=self.expression(right);
                let (Some(l),Some(r))=(l,r) else{return None};
                match operator {
                    B::Add if l==T::Text&&r==T::Text=>Some(T::Text),
                    B::Add|B::Subtract|B::Multiply|B::Divide|B::Remainder if is_numeric(&l)&&is_numeric(&r)=>{
                        if l==T::Decimal||r==T::Decimal{Some(T::Decimal)}else{Some(T::Integer)}
                    }
                    B::And|B::Or if l==T::Boolean&&r==T::Boolean=>Some(T::Boolean),
                    B::Equal|B::NotEqual if l==r=>Some(T::Boolean),
                    B::Less|B::LessEqual|B::Greater|B::GreaterEqual if l==r&&(is_numeric(&l)||l==T::Text)=>Some(T::Boolean),
                    B::Add=>{self.error(*span,"'+' requires two numbers or two text values");None},
                    B::And|B::Or=>{self.error(*span,"logical operators require boolean operands");None},
                    B::Equal|B::NotEqual=>{self.error(*span,"equality operands must have the same type");None},
                    B::Less|B::LessEqual|B::Greater|B::GreaterEqual=>{self.error(*span,"comparison requires matching numeric or text operands");None},
                    _=>{self.error(*span,"arithmetic operators require numeric operands");None}
                }
            }
            E::Call{callee,arguments,span} => {
                let E::Identifier(name,_) = callee.as_ref() else {
                    self.error(*span,"only named functions can be called in this language version"); return None;
                };
                let Some(signature)=self.functions.get(name).cloned() else {
                    self.error(*span,format!("unknown function '{name}'"));
                    for arg in arguments { self.expression(arg); }
                    return None;
                };
                if arguments.len()!=signature.parameters.len(){
                    self.error(*span,format!("function '{name}' expects {} argument(s), got {}",signature.parameters.len(),arguments.len()));
                }
                for (index,arg) in arguments.iter().enumerate(){
                    let actual=self.expression(arg);
                    if let (Some(actual),Some(expected))=(actual,signature.parameters.get(index)){
                        self.require_compatible(expected,&actual,arg.span(),"function argument");
                    }
                }
                if signature.return_type==T::Unit {None}else{Some(signature.return_type)}
            }
        }
    }
    fn require_compatible(&mut self,expected:&T,actual:&T,span:Span,context:&str){
        if expected!=actual {self.error(span,format!("{context} has type {actual:?}; expected {expected:?}"));}
    }
    fn fallback_span(&self)->Span{
        // A declaration without an initializer has no dedicated span in AST v0.1.
        Span{start:0,end:0,line:1,column:1,end_line:1,end_column:1}
    }
}
fn is_numeric(ty:&T)->bool{matches!(ty,T::Integer|T::Decimal)}

#[cfg(test)]
mod tests{
 use super::*;
 use apolix_parser::parse;
 fn check(source:&str)->Result<SemanticModel,Vec<SemanticError>>{
  let p=parse(source).expect("test source must parse"); analyze(&p)
 }
 #[test]fn accepts_valid_variables_and_expressions(){
  assert!(check("project \"P\"\nbegin\ndefine count as integer = 2\nchange count to count + 1\ndisplay count\nfinish").is_ok());
 }
 #[test]fn detects_undefined_names_and_duplicate_declarations(){
  let e=check("project \"P\"\nbegin\ndefine a as integer = missing\ndefine a as integer = 1\nfinish").unwrap_err();
  assert!(e.iter().any(|x|x.message.contains("undefined variable 'missing'")));
  assert!(e.iter().any(|x|x.message.contains("already declared")));
 }
 #[test]fn checks_condition_and_arithmetic_types(){
  let e=check("project \"P\"\nbegin\nwhen 42 then\ndisplay 1 + true\nendwhen\nfinish").unwrap_err();
  assert!(e.iter().any(|x|x.message.contains("when condition")));
  assert!(e.iter().any(|x|x.message.contains("numeric operands")));
 }
 #[test]fn validates_function_arguments_and_returns(){
  let source="project \"P\"\nbegin\nfunction twice(x as integer) produces integer\ngive x * 2\nendfunction\ndefine result as integer = twice(3)\nfinish";
  assert!(check(source).is_ok());
  let bad="project \"P\"\nbegin\nfunction twice(x as integer) produces integer\ngive \"wrong\"\nendfunction\nfinish";
  assert!(check(bad).is_err());
 }
 #[test]fn reports_unknown_function_and_wrong_argument_count(){
  assert!(check("project \"P\"\nbegin\ndisplay missing(1)\nfinish").is_err());
  assert!(check("project \"P\"\nbegin\nfunction f(x as integer) produces integer\ngive x\nendfunction\ndisplay f()\nfinish").is_err());
 }
}
