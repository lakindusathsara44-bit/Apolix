//! APXB 0.1/0.2 binary container: bounded, little-endian, UTF-8, and CRC-32.
use crate::*;
use apolix_ir::{
    BinaryOperator, BlockId, Constant, FunctionId, IrType, LocalId, UnaryOperator, ValueId,
};
use apolix_lexer::Span;
use std::{convert::TryFrom, fs, io::Read, path::Path};

const HEADER: usize = 20;
const MAX_FILE: usize = 64 * 1024 * 1024;
const MAX_STRING: usize = 16 * 1024 * 1024;
const MAX_ITEMS: usize = 100_000;

fn span0() -> Span {
    Span {
        start: 0,
        end: 0,
        line: 1,
        column: 1,
        end_line: 1,
        end_column: 1,
    }
}
fn err(s: impl Into<String>) -> BytecodeError {
    BytecodeError {
        message: s.into(),
        span: span0(),
    }
}

struct W(Vec<u8>);
impl W {
    fn u8(&mut self, v: u8) {
        self.0.push(v)
    }
    fn u32(&mut self, v: u32) {
        self.0.extend(v.to_le_bytes())
    }
    fn u64(&mut self, v: u64) {
        self.0.extend(v.to_le_bytes())
    }
    fn i64(&mut self, v: i64) {
        self.0.extend(v.to_le_bytes())
    }
    fn count(&mut self, n: usize) -> Result<(), BytecodeError> {
        if n > MAX_ITEMS {
            return Err(err("APXB collection limit exceeded"));
        }
        self.u32(u32::try_from(n).map_err(|_| err("APXB collection length overflow"))?);
        Ok(())
    }
    fn str(&mut self, s: &str) -> Result<(), BytecodeError> {
        if s.len() > MAX_STRING {
            return Err(err("APXB string limit exceeded"));
        }
        self.u32(u32::try_from(s.len()).map_err(|_| err("APXB string length overflow"))?);
        self.0.extend(s.as_bytes());
        Ok(())
    }
    fn span(&mut self, s: Span) -> Result<(), BytecodeError> {
        for n in [s.start, s.end, s.line, s.column, s.end_line, s.end_column] {
            self.u64(u64::try_from(n).map_err(|_| err("source span overflow"))?)
        }
        Ok(())
    }
    fn ty(&mut self, t: &IrType) {
        self.u8(match t {
            IrType::Text => 0,
            IrType::Int => 1,
            IrType::Real => 2,
            IrType::Bool => 3,
            IrType::Byte => 4,
            IrType::Unit => 5,
            IrType::Null => 6,
        })
    }
    fn func(&mut self, x: FunctionId) {
        self.u32(x.0)
    }
    fn block(&mut self, x: BlockId) {
        self.u32(x.0)
    }
    fn local(&mut self, x: LocalId) {
        self.u32(x.0)
    }
    fn value(&mut self, x: ValueId) {
        self.u32(x.0)
    }
    fn program(&mut self, p: &BytecodeProgram) -> Result<(), BytecodeError> {
        self.str(&p.name)?;
        self.count(p.functions.len())?;
        for f in &p.functions {
            self.function(f)?
        }
        self.function(&p.main)
    }
    fn function(&mut self, f: &BytecodeFunction) -> Result<(), BytecodeError> {
        self.func(f.id);
        self.str(&f.name)?;
        self.count(f.parameters.len())?;
        for p in &f.parameters {
            self.str(&p.name)?;
            self.local(p.local);
            self.ty(&p.ty);
            self.span(p.span)?
        }
        self.ty(&f.return_type);
        self.count(f.locals.len())?;
        for l in &f.locals {
            self.local(l.id);
            self.str(&l.name)?;
            self.ty(&l.ty);
            self.u8(l.mutable as u8);
            self.u8(l.parameter as u8);
            self.span(l.span)?
        }
        self.count(f.blocks.len())?;
        for b in &f.blocks {
            self.block(b.id);
            self.count(b.instructions.len())?;
            for i in &b.instructions {
                self.op(&i.operation)?;
                self.span(i.span)?
            }
            match &b.terminator {
                None => self.u8(0),
                Some(t) => {
                    self.u8(1);
                    self.term(t)
                }
            }
        }
        self.block(f.entry);
        self.span(f.span)
    }
    fn op(&mut self, o: &BytecodeOperation) -> Result<(), BytecodeError> {
        match o {
            BytecodeOperation::Constant {
                destination,
                constant,
            } => {
                self.u8(0);
                self.value(*destination);
                match constant {
                    Constant::Int(v) => {
                        self.u8(0);
                        self.i64(*v)
                    }
                    Constant::Real(v) => {
                        self.u8(1);
                        self.str(v)?
                    }
                    Constant::Text(v) => {
                        self.u8(2);
                        self.str(v)?
                    }
                    Constant::Bool(v) => {
                        self.u8(3);
                        self.u8(*v as u8)
                    }
                    Constant::Null => self.u8(4),
                }
            }
            BytecodeOperation::LoadLocal { destination, local } => {
                self.u8(1);
                self.value(*destination);
                self.local(*local)
            }
            BytecodeOperation::StoreLocal { local, value } => {
                self.u8(2);
                self.local(*local);
                self.value(*value)
            }
            BytecodeOperation::Unary {
                destination,
                operator,
                operand,
            } => {
                self.u8(3);
                self.value(*destination);
                self.u8(match operator {
                    UnaryOperator::Positive => 0,
                    UnaryOperator::Negative => 1,
                    UnaryOperator::Not => 2,
                });
                self.value(*operand)
            }
            BytecodeOperation::Binary {
                destination,
                operator,
                left,
                right,
            } => {
                self.u8(4);
                self.value(*destination);
                self.u8(match operator {
                    BinaryOperator::Add => 0,
                    BinaryOperator::Subtract => 1,
                    BinaryOperator::Multiply => 2,
                    BinaryOperator::Divide => 3,
                    BinaryOperator::Remainder => 4,
                    BinaryOperator::Equal => 5,
                    BinaryOperator::NotEqual => 6,
                    BinaryOperator::Less => 7,
                    BinaryOperator::LessEqual => 8,
                    BinaryOperator::Greater => 9,
                    BinaryOperator::GreaterEqual => 10,
                    BinaryOperator::And => 11,
                    BinaryOperator::Or => 12,
                });
                self.value(*left);
                self.value(*right)
            }
            BytecodeOperation::Call {
                destination,
                function,
                arguments,
            } => {
                self.u8(5);
                match destination {
                    None => self.u8(0),
                    Some(v) => {
                        self.u8(1);
                        self.value(*v)
                    }
                }
                self.func(*function);
                self.count(arguments.len())?;
                for v in arguments {
                    self.value(*v)
                }
            }
            BytecodeOperation::Output { value } => {
                self.u8(6);
                self.value(*value)
            }
            BytecodeOperation::ToText {
                destination,
                operand,
            } => {
                self.u8(7);
                self.value(*destination);
                self.value(*operand);
            }
        }
        Ok(())
    }
    fn term(&mut self, t: &BytecodeTerminator) {
        match t {
            BytecodeTerminator::Jump(b) => {
                self.u8(0);
                self.block(*b)
            }
            BytecodeTerminator::Branch {
                condition,
                then_block,
                else_block,
            } => {
                self.u8(1);
                self.value(*condition);
                self.block(*then_block);
                self.block(*else_block)
            }
            BytecodeTerminator::Return(v) => {
                self.u8(2);
                match v {
                    None => self.u8(0),
                    Some(x) => {
                        self.u8(1);
                        self.value(*x)
                    }
                }
            }
            BytecodeTerminator::Halt => self.u8(3),
            BytecodeTerminator::Unreachable => self.u8(4),
        }
    }
}

struct R<'a> {
    b: &'a [u8],
    p: usize,
    version: u16,
}
impl<'a> R<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], BytecodeError> {
        let e = self
            .p
            .checked_add(n)
            .ok_or_else(|| err("APXB offset overflow"))?;
        if e > self.b.len() {
            return Err(err("truncated APXB payload"));
        }
        let s = &self.b[self.p..e];
        self.p = e;
        Ok(s)
    }
    fn array<const N: usize>(&mut self) -> Result<[u8; N], BytecodeError> {
        self.take(N)?
            .try_into()
            .map_err(|_| err("truncated APXB payload"))
    }
    fn u8(&mut self) -> Result<u8, BytecodeError> {
        let [byte] = self.array::<1>()?;
        Ok(byte)
    }
    fn u32(&mut self) -> Result<u32, BytecodeError> {
        Ok(u32::from_le_bytes(self.array()?))
    }
    fn u64(&mut self) -> Result<u64, BytecodeError> {
        Ok(u64::from_le_bytes(self.array()?))
    }
    fn i64(&mut self) -> Result<i64, BytecodeError> {
        Ok(i64::from_le_bytes(self.array()?))
    }
    fn count(&mut self) -> Result<usize, BytecodeError> {
        let n = self.u32()? as usize;
        if n > MAX_ITEMS {
            return Err(err("APXB collection limit exceeded"));
        }
        Ok(n)
    }
    fn str(&mut self) -> Result<String, BytecodeError> {
        let n = self.u32()? as usize;
        if n > MAX_STRING {
            return Err(err("APXB string limit exceeded"));
        }
        String::from_utf8(self.take(n)?.to_vec()).map_err(|_| err("invalid UTF-8 in APXB"))
    }
    fn bool(&mut self) -> Result<bool, BytecodeError> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(err("invalid APXB boolean")),
        }
    }
    fn span(&mut self) -> Result<Span, BytecodeError> {
        let mut a = [0usize; 6];
        for x in &mut a {
            *x = usize::try_from(self.u64()?).map_err(|_| err("APXB span value out of range"))?
        }
        Ok(Span {
            start: a[0],
            end: a[1],
            line: a[2],
            column: a[3],
            end_line: a[4],
            end_column: a[5],
        })
    }
    fn ty(&mut self) -> Result<IrType, BytecodeError> {
        match self.u8()? {
            0 => Ok(IrType::Text),
            1 => Ok(IrType::Int),
            2 => Ok(IrType::Real),
            3 => Ok(IrType::Bool),
            4 => Ok(IrType::Byte),
            5 => Ok(IrType::Unit),
            6 if self.version >= 3 => Ok(IrType::Null),
            _ => Err(err("unknown APXB type tag")),
        }
    }
    fn fid(&mut self) -> Result<FunctionId, BytecodeError> {
        Ok(FunctionId(self.u32()?))
    }
    fn bid(&mut self) -> Result<BlockId, BytecodeError> {
        Ok(BlockId(self.u32()?))
    }
    fn lid(&mut self) -> Result<LocalId, BytecodeError> {
        Ok(LocalId(self.u32()?))
    }
    fn vid(&mut self) -> Result<ValueId, BytecodeError> {
        Ok(ValueId(self.u32()?))
    }
    fn program(&mut self, v: u16) -> Result<BytecodeProgram, BytecodeError> {
        let name = self.str()?;
        let n = self.count()?;
        let mut functions = Vec::with_capacity(n);
        for _ in 0..n {
            functions.push(self.function()?)
        }
        let main = self.function()?;
        Ok(BytecodeProgram {
            version: v,
            name,
            functions,
            main,
        })
    }
    fn function(&mut self) -> Result<BytecodeFunction, BytecodeError> {
        let id = self.fid()?;
        let name = self.str()?;
        let n = self.count()?;
        let mut parameters = Vec::with_capacity(n);
        for _ in 0..n {
            parameters.push(BytecodeParameter {
                name: self.str()?,
                local: self.lid()?,
                ty: self.ty()?,
                span: self.span()?,
            })
        }
        let return_type = self.ty()?;
        let n = self.count()?;
        let mut locals = Vec::with_capacity(n);
        for _ in 0..n {
            locals.push(BytecodeLocal {
                id: self.lid()?,
                name: self.str()?,
                ty: self.ty()?,
                mutable: self.bool()?,
                parameter: self.bool()?,
                span: self.span()?,
            })
        }
        let n = self.count()?;
        let mut blocks = Vec::with_capacity(n);
        for _ in 0..n {
            let id = self.bid()?;
            let m = self.count()?;
            let mut instructions = Vec::with_capacity(m);
            for _ in 0..m {
                instructions.push(BytecodeInstruction {
                    operation: self.op()?,
                    span: self.span()?,
                })
            }
            let terminator = match self.u8()? {
                0 => None,
                1 => Some(self.term()?),
                _ => return Err(err("invalid APXB terminator marker")),
            };
            blocks.push(BytecodeBlock {
                id,
                instructions,
                terminator,
            })
        }
        let entry = self.bid()?;
        let span = self.span()?;
        Ok(BytecodeFunction {
            id,
            name,
            parameters,
            return_type,
            locals,
            blocks,
            entry,
            span,
        })
    }
    fn op(&mut self) -> Result<BytecodeOperation, BytecodeError> {
        Ok(match self.u8()? {
            0 => {
                let destination = self.vid()?;
                let constant = match self.u8()? {
                    0 => Constant::Int(self.i64()?),
                    1 => Constant::Real(self.str()?),
                    2 => Constant::Text(self.str()?),
                    3 => Constant::Bool(self.bool()?),
                    4 if self.version >= 3 => Constant::Null,
                    _ => return Err(err("unknown APXB constant tag")),
                };
                BytecodeOperation::Constant {
                    destination,
                    constant,
                }
            }
            1 => BytecodeOperation::LoadLocal {
                destination: self.vid()?,
                local: self.lid()?,
            },
            2 => BytecodeOperation::StoreLocal {
                local: self.lid()?,
                value: self.vid()?,
            },
            3 => {
                let destination = self.vid()?;
                let operator = match self.u8()? {
                    0 => UnaryOperator::Positive,
                    1 => UnaryOperator::Negative,
                    2 => UnaryOperator::Not,
                    _ => return Err(err("unknown APXB unary operator")),
                };
                BytecodeOperation::Unary {
                    destination,
                    operator,
                    operand: self.vid()?,
                }
            }
            4 => {
                let destination = self.vid()?;
                let operator = match self.u8()? {
                    0 => BinaryOperator::Add,
                    1 => BinaryOperator::Subtract,
                    2 => BinaryOperator::Multiply,
                    3 => BinaryOperator::Divide,
                    4 => BinaryOperator::Remainder,
                    5 => BinaryOperator::Equal,
                    6 => BinaryOperator::NotEqual,
                    7 => BinaryOperator::Less,
                    8 => BinaryOperator::LessEqual,
                    9 => BinaryOperator::Greater,
                    10 => BinaryOperator::GreaterEqual,
                    11 => BinaryOperator::And,
                    12 => BinaryOperator::Or,
                    _ => return Err(err("unknown APXB binary operator")),
                };
                BytecodeOperation::Binary {
                    destination,
                    operator,
                    left: self.vid()?,
                    right: self.vid()?,
                }
            }
            5 => {
                let destination = match self.u8()? {
                    0 => None,
                    1 => Some(self.vid()?),
                    _ => return Err(err("invalid APXB optional value marker")),
                };
                let function = self.fid()?;
                let n = self.count()?;
                let mut arguments = Vec::with_capacity(n);
                for _ in 0..n {
                    arguments.push(self.vid()?)
                }
                BytecodeOperation::Call {
                    destination,
                    function,
                    arguments,
                }
            }
            6 => BytecodeOperation::Output { value: self.vid()? },
            7 => BytecodeOperation::ToText {
                destination: self.vid()?,
                operand: self.vid()?,
            },
            _ => return Err(err("unknown APXB instruction tag")),
        })
    }
    fn term(&mut self) -> Result<BytecodeTerminator, BytecodeError> {
        Ok(match self.u8()? {
            0 => BytecodeTerminator::Jump(self.bid()?),
            1 => BytecodeTerminator::Branch {
                condition: self.vid()?,
                then_block: self.bid()?,
                else_block: self.bid()?,
            },
            2 => {
                let v = match self.u8()? {
                    0 => None,
                    1 => Some(self.vid()?),
                    _ => return Err(err("invalid APXB return marker")),
                };
                BytecodeTerminator::Return(v)
            }
            3 => BytecodeTerminator::Halt,
            4 => BytecodeTerminator::Unreachable,
            _ => return Err(err("unknown APXB terminator tag")),
        })
    }
}
fn crc32(data: &[u8]) -> u32 {
    let mut c = !0u32;
    for b in data {
        c ^= u32::from(*b);
        for _ in 0..8 {
            c = if c & 1 == 1 {
                (c >> 1) ^ 0xEDB8_8320
            } else {
                c >> 1
            }
        }
    }
    !c
}

/// Encode verified bytecode as APXB 0.1. Header: magic, version, zero flags,
/// payload byte length, CRC-32; all integers are little-endian.
pub fn encode(program: &BytecodeProgram) -> Result<Vec<u8>, Vec<BytecodeError>> {
    verify(program)?;
    let mut w = W(Vec::new());
    w.program(program).map_err(|e| vec![e])?;
    if w.0.len() > MAX_FILE - HEADER {
        return Err(vec![err("APXB file size limit exceeded")]);
    }
    let mut out = Vec::with_capacity(HEADER + w.0.len());
    out.extend(BYTECODE_MAGIC);
    out.extend(BYTECODE_VERSION.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out.extend((w.0.len() as u64).to_le_bytes());
    out.extend(crc32(&w.0).to_le_bytes());
    out.extend(w.0);
    Ok(out)
}
/// Decode and verify a complete APXB 0.1 image; rejects malformed or trailing bytes.
pub fn decode(bytes: &[u8]) -> Result<BytecodeProgram, Vec<BytecodeError>> {
    if bytes.len() > MAX_FILE {
        return Err(vec![err("APXB file size limit exceeded")]);
    }
    let Some(header) = bytes
        .get(..HEADER)
        .and_then(|h| <&[u8; HEADER]>::try_from(h).ok())
    else {
        return Err(vec![err("truncated APXB header")]);
    };
    if bytes.get(..4) != Some(&BYTECODE_MAGIC[..]) {
        return Err(vec![err("invalid APXB magic")]);
    }
    let version = u16::from_le_bytes([header[4], header[5]]);
    if !(MIN_BYTECODE_VERSION..=BYTECODE_VERSION).contains(&version) {
        return Err(vec![err(format!("unsupported APXB version {version}"))]);
    }
    if u16::from_le_bytes([header[6], header[7]]) != 0 {
        return Err(vec![err("unsupported APXB flags")]);
    }
    let len = u64::from_le_bytes(std::array::from_fn(|i| header[8 + i]));
    let len = usize::try_from(len).map_err(|_| vec![err("APXB payload length out of range")])?;
    let Some(payload) = bytes.get(HEADER..) else {
        return Err(vec![err("truncated APXB header")]);
    };
    if len != payload.len() {
        return Err(vec![err("APXB payload length mismatch")]);
    }
    let expected = u32::from_le_bytes(std::array::from_fn(|i| header[16 + i]));
    if crc32(payload) != expected {
        return Err(vec![err("APXB checksum mismatch")]);
    }
    let mut r = R {
        b: payload,
        p: 0,
        version,
    };
    let program = r.program(version).map_err(|e| vec![e])?;
    if r.p != payload.len() {
        return Err(vec![err("trailing bytes after APXB program")]);
    }
    verify(&program)?;
    Ok(program)
}
/// Serialize a verified program to disk.
pub fn write_file(
    path: impl AsRef<Path>,
    program: &BytecodeProgram,
) -> Result<(), Vec<BytecodeError>> {
    let bytes = encode(program)?;
    fs::write(path, bytes).map_err(|e| vec![err(format!("APXB write failed: {e}"))])
}
/// Read a bounded APXB file and validate it before returning.
pub fn read_file(path: impl AsRef<Path>) -> Result<BytecodeProgram, Vec<BytecodeError>> {
    let meta = fs::metadata(path.as_ref())
        .map_err(|e| vec![err(format!("APXB metadata read failed: {e}"))])?;
    if meta.len() > MAX_FILE as u64 {
        return Err(vec![err("APXB file size limit exceeded")]);
    }
    let file =
        fs::File::open(path.as_ref()).map_err(|e| vec![err(format!("APXB open failed: {e}"))])?;
    let mut data = Vec::new();
    file.take((MAX_FILE + 1) as u64)
        .read_to_end(&mut data)
        .map_err(|e| vec![err(format!("APXB read failed: {e}"))])?;
    if data.len() > MAX_FILE {
        return Err(vec![err("APXB file size limit exceeded")]);
    }
    decode(&data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use apolix_parser::parse_core;
    use apolix_semantics::analyze_core;
    fn sample() -> BytecodeProgram {
        let ast=parse_core(r#"apolix "RoundTrip" { main { var n: Int := 4; when n > 1 { out("සිංහල"); } else { out("no"); } loop 2 times { out(n); } } fn twice(x: Int) -> Int { return x * 2; } }"#).expect("parse");
        let sem = analyze_core(&ast).expect("semantic");
        let ir = apolix_ir::lower(&ast, &sem).expect("IR");
        crate::lower(&ir).expect("bytecode")
    }
    #[test]
    fn crc32_matches_the_standard_check_vector() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn round_trip_preserves_entire_program() {
        let p = sample();
        let b = encode(&p).expect("encode");
        assert_eq!(&b[..4], b"APXB");
        assert_eq!(decode(&b).expect("decode"), p)
    }
    #[test]
    fn decodes_apxb_v1_programs_without_v2_operations() {
        let mut program = sample();
        program.version = 1;
        let mut bytes = encode(&program).expect("encode compatible program");
        bytes[4..6].copy_from_slice(&1u16.to_le_bytes());
        let decoded = decode(&bytes).expect("APXB 0.1 remains readable");
        assert_eq!(decoded.version, 1);
        assert_eq!(decoded, program);
    }

    #[test]
    fn rejects_bad_magic_truncation_and_trailing_data() {
        let b = encode(&sample()).unwrap();
        let mut bad = b.clone();
        bad[0] = 0;
        assert!(decode(&bad).is_err());
        assert!(decode(&b[..8]).is_err());
        let mut extra = b;
        extra.push(0);
        assert!(decode(&extra).is_err())
    }
    #[test]
    fn rejects_checksum_version_and_flags() {
        let b = encode(&sample()).unwrap();
        let mut crc = b.clone();
        *crc.last_mut().unwrap() ^= 1;
        assert!(decode(&crc).is_err());
        let mut ver = b.clone();
        ver[4] = 4;
        assert!(decode(&ver).is_err());
        let mut flags = b;
        flags[6] = 1;
        assert!(decode(&flags).is_err())
    }
    #[test]
    fn to_text_operation_round_trips_in_apxb_v3() {
        let ast = parse_core(r#"apolix "ToText" { main { out(to_text(7)); } }"#).expect("parse");
        let sem = analyze_core(&ast).expect("semantic");
        let ir = apolix_ir::lower(&ast, &sem).expect("IR");
        let program = crate::lower(&ir).expect("bytecode");
        assert_eq!(program.version, 3);
        let bytes = encode(&program).expect("encode");
        assert_eq!(decode(&bytes).expect("decode"), program);
    }

    #[test]
    fn apxb_v1_cannot_contain_v2_operations() {
        let ast = parse_core(r#"apolix "ToText" { main { out(to_text(7)); } }"#).expect("parse");
        let sem = analyze_core(&ast).expect("semantic");
        let ir = apolix_ir::lower(&ast, &sem).expect("IR");
        let mut program = crate::lower(&ir).expect("bytecode");
        program.version = 1;
        assert!(crate::verify(&program).is_err());
    }

    #[test]
    fn file_round_trip() {
        let p = sample();
        let path = std::env::temp_dir().join(format!("apolix-{}.apxb", std::process::id()));
        write_file(&path, &p).unwrap();
        assert_eq!(read_file(&path).unwrap(), p);
        fs::remove_file(path).unwrap()
    }
}
