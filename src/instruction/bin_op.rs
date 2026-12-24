mod assign;
mod bitwise;
mod concat;
mod filter;
mod logic;
mod map;
mod math;
mod partition;
use std::sync::LazyLock;

use super::{
    Exec, ExecResult, Instruction, InstructionWithRange, Recreate, local_variable::LocalVariables,
    reduce,
};
use crate::{
    self as simplesl, BinOperator, Interpreter,
    errors::{ErrorWithRange, InvalidBinaryOperation},
    instruction::{
        BaseInstruction,
        bin_op::{
            add::Add,
            assign::{Assign, add::AssignAdd},
            logic::{And, Or},
        },
        panic::Panic,
        parsing_context::ParsingContext,
    },
    range_from_2_ranges,
    variable::{ReturnType, Type, Variable},
};
pub use math::{add, multiply, pow, subtract};
use math::{divide, modulo};
use pest::iterators::Pair;
use simplesl_macros::var_type;
use simplesl_parser::Rule;

pub static ACCEPTED_NUM_TYPE: LazyLock<Type> =
    LazyLock::new(|| var_type!((int, int) | (float, float)));

pub fn can_be_used_int(lhs: &Type, rhs: &Type) -> bool {
    lhs.matches(&Type::Int) && rhs.matches(&Type::Int)
}

pub fn can_be_used_num(lhs: &Type, rhs: &Type) -> bool {
    let lhs = lhs.clone();
    let rhs = rhs.clone();
    var_type!((lhs, rhs)).matches(&ACCEPTED_NUM_TYPE)
}

#[derive(Debug)]
pub struct BinOperation {
    pub lhs: Instruction,
    pub rhs: Instruction,
    pub op: BinOperator,
}

impl BaseInstruction for BinOperation {}

impl Exec for BinOperation {
    fn exec(&self, interpreter: &mut Interpreter) -> ExecResult {
        let lhs = self.lhs.exec(interpreter)?;
        let rhs = self.rhs.exec(interpreter)?;
        Ok(match self.op {
            BinOperator::Subtract => lhs - rhs,
            BinOperator::Multiply => lhs * rhs,
            BinOperator::Divide => divide::exec(lhs, rhs)?,
            BinOperator::Modulo => modulo::exec(lhs, rhs)?,
            BinOperator::Pow => pow::exec(lhs, rhs)?,
            BinOperator::Equal => (lhs == rhs).into(),
            BinOperator::NotEqual => (lhs != rhs).into(),
            BinOperator::Greater => (lhs > rhs).into(),
            BinOperator::GreaterOrEqual => (lhs >= rhs).into(),
            BinOperator::Lower => (lhs < rhs).into(),
            BinOperator::LowerOrEqual => (lhs <= rhs).into(),
            BinOperator::BitwiseAnd => lhs & rhs,
            BinOperator::BitwiseOr => lhs | rhs,
            BinOperator::Xor => lhs ^ rhs,
            BinOperator::LShift => lhs << rhs,
            BinOperator::RShift => lhs >> rhs,
            BinOperator::AssignSubtract => assign::exec(lhs, rhs, |lhs, rhs| lhs - rhs),
            BinOperator::AssignMultiply => assign::exec(lhs, rhs, |lhs, rhs| lhs * rhs),
            BinOperator::AssignDivide => assign::try_exec(lhs, rhs, divide::exec)?,
            BinOperator::AssignModulo => assign::try_exec(lhs, rhs, modulo::exec)?,
            BinOperator::AssignLShift => assign::exec(lhs, rhs, |lhs, rhs| lhs << rhs),
            BinOperator::AssignRShift => assign::exec(lhs, rhs, |lhs, rhs| lhs >> rhs),
            BinOperator::AssignBitwiseAnd => assign::exec(lhs, rhs, |lhs, rhs| lhs & rhs),
            BinOperator::AssignBitwiseOr => assign::exec(lhs, rhs, |lhs, rhs| lhs | rhs),
            BinOperator::AssignXor => assign::exec(lhs, rhs, |lhs, rhs| lhs ^ rhs),
            BinOperator::AssignPow => assign::try_exec(lhs, rhs, pow::exec)?,
            _ => unreachable!(),
        })
    }
}

impl Recreate for BinOperation {
    fn recreate(&self, local_variables: &mut LocalVariables) -> Instruction {
        let lhs = self.lhs.recreate(local_variables);
        let rhs = self.rhs.recreate(local_variables);
        match self.op {
            BinOperator::Subtract => subtract::create_from_instructions(lhs, rhs),
            BinOperator::Multiply => multiply::create_from_instructions(lhs, rhs),
            BinOperator::Equal => {
                create_from_instructions_with_exec(lhs, rhs, BinOperator::Equal, |lhs, rhs| {
                    (lhs == rhs).into()
                })
            }
            BinOperator::NotEqual => {
                create_from_instructions_with_exec(lhs, rhs, BinOperator::NotEqual, |lhs, rhs| {
                    (lhs != rhs).into()
                })
            }
            BinOperator::Greater => {
                create_from_instructions_with_exec(lhs, rhs, BinOperator::Greater, |lhs, rhs| {
                    (lhs > rhs).into()
                })
            }
            BinOperator::GreaterOrEqual => create_from_instructions_with_exec(
                lhs,
                rhs,
                BinOperator::GreaterOrEqual,
                |lhs, rhs| (lhs >= rhs).into(),
            ),
            BinOperator::Lower => {
                create_from_instructions_with_exec(lhs, rhs, BinOperator::Lower, |lhs, rhs| {
                    (lhs < rhs).into()
                })
            }
            BinOperator::LowerOrEqual => create_from_instructions_with_exec(
                lhs,
                rhs,
                BinOperator::LowerOrEqual,
                |lhs, rhs| (lhs <= rhs).into(),
            ),
            BinOperator::BitwiseAnd => {
                create_from_instructions_with_exec(lhs, rhs, BinOperator::BitwiseAnd, |lhs, rhs| {
                    lhs & rhs
                })
            }
            BinOperator::BitwiseOr => {
                create_from_instructions_with_exec(lhs, rhs, BinOperator::BitwiseOr, |lhs, rhs| {
                    lhs | rhs
                })
            }
            BinOperator::Xor => {
                create_from_instructions_with_exec(lhs, rhs, BinOperator::Xor, |lhs, rhs| lhs ^ rhs)
            }
            op => Self { lhs, rhs, op }.into(),
        }
    }
}

impl ReturnType for BinOperation {
    fn return_type(&self) -> Type {
        let lhs = self.lhs.return_type();
        match self.op {
            BinOperator::Equal
            | BinOperator::NotEqual
            | BinOperator::Greater
            | BinOperator::GreaterOrEqual
            | BinOperator::Lower
            | BinOperator::LowerOrEqual => Type::Bool,
            BinOperator::Subtract
            | BinOperator::Multiply
            | BinOperator::Divide
            | BinOperator::Pow
            | BinOperator::BitwiseAnd
            | BinOperator::BitwiseOr
            | BinOperator::Xor => lhs,
            BinOperator::LShift | BinOperator::RShift | BinOperator::Modulo => Type::Int,
            _ => lhs.mut_element_type().unwrap_or(Type::Never),
        }
    }
}

impl InstructionWithRange {
    pub fn create_infix(
        op: Pair<'_, Rule>,
        lhs: Self,
        rhs: Self,
        parsing_context: &ParsingContext,
        errors: &mut Vec<ErrorWithRange>,
    ) -> Self {
        let range = range_from_2_ranges(&lhs.range, &rhs.range);
        let instruction = Instruction::create_infix(op, lhs, rhs, parsing_context, errors);
        Self { instruction, range }
    }
}

impl Instruction {
    fn create_infix(
        op: Pair<'_, Rule>,
        lhs: InstructionWithRange,
        rhs: InstructionWithRange,
        parsing_context: &ParsingContext,
        errors: &mut Vec<ErrorWithRange>,
    ) -> Self {
        let rule = op.as_rule();
        if rule == Rule::reduce {
            return reduce::create_instruction(lhs, op, rhs, parsing_context, errors);
        }
        let op = BinOperator::from(rule);

        match op {
            BinOperator::Add => {
                return Add::create_instruction(lhs, rhs, errors);
            }
            BinOperator::Assign => {
                return Assign::create_instruction(lhs, rhs, errors);
            }
            BinOperator::AssignAdd => {
                return AssignAdd::create_instruction(lhs, rhs, errors);
            }
            BinOperator::Partition => {
                return partition::Partition::create_instruction(lhs, rhs, errors);
            }
            BinOperator::Filter => {
                return filter::Filter::create_instruction(lhs, rhs, errors);
            }
            BinOperator::Map => {
                return map::Map::create_instruction(lhs, rhs, errors);
            }
            _ => (),
        }

        let lhs_type = lhs.return_type();
        let rhs_type = rhs.return_type();
        if !can_be_used(&lhs_type, &rhs_type, op) {
            let error = InvalidBinaryOperation {
                lhs: lhs_type,
                op,
                rhs: rhs_type,
            }
            .into();
            let span = range_from_2_ranges(&lhs.range, &rhs.range);
            errors.push(ErrorWithRange { error, range: span });
            return Panic.into();
        }
        match op {
            BinOperator::And => And {
                lhs: lhs.instruction,
                rhs: rhs.instruction,
            }
            .into(),
            BinOperator::Or => Or {
                lhs: lhs.instruction,
                rhs: rhs.instruction,
            }
            .into(),
            _ => BinOperation {
                lhs: lhs.instruction,
                rhs: rhs.instruction,
                op,
            }
            .into(),
        }
    }
}

fn can_be_used(lhs: &Type, rhs: &Type, op: BinOperator) -> bool {
    match op {
        BinOperator::Subtract
        | BinOperator::Multiply
        | BinOperator::Divide
        | BinOperator::Pow
        | BinOperator::Lower
        | BinOperator::LowerOrEqual
        | BinOperator::Greater
        | BinOperator::GreaterOrEqual => can_be_used_num(lhs, rhs),
        BinOperator::LShift | BinOperator::RShift | BinOperator::Modulo => {
            can_be_used_int(lhs, rhs)
        }
        BinOperator::Equal | BinOperator::NotEqual => true,
        BinOperator::And | BinOperator::Or => lhs.matches(&Type::Bool) && rhs.matches(&Type::Bool),
        BinOperator::BitwiseAnd | BinOperator::BitwiseOr | BinOperator::Xor => {
            bitwise::can_be_used(lhs, rhs)
        }
        BinOperator::AssignSubtract
        | BinOperator::AssignMultiply
        | BinOperator::AssignDivide
        | BinOperator::AssignPow => assign::can_be_used(lhs, rhs, can_be_used_num, return_type),
        BinOperator::AssignModulo | BinOperator::AssignLShift | BinOperator::AssignRShift => {
            assign::can_be_used(lhs, rhs, can_be_used_int, return_type)
        }
        BinOperator::AssignBitwiseAnd | BinOperator::AssignBitwiseOr | BinOperator::AssignXor => {
            assign::can_be_used(lhs, rhs, bitwise::can_be_used, return_type)
        }
        _ => unreachable!(),
    }
}

fn return_type(lhs: &Type, rhs: &Type) -> Type {
    if var_type!([]).matches(lhs) {
        lhs.clone()
    } else {
        rhs.clone()
    }
}

pub fn create_from_instructions_with_exec<T: FnOnce(Variable, Variable) -> Variable>(
    lhs: Instruction,
    rhs: Instruction,
    op: BinOperator,
    exec: T,
) -> Instruction {
    let (Some(lhs), Some(rhs)) = (
        lhs.downcast_ref::<Variable>(),
        rhs.downcast_ref::<Variable>(),
    ) else {
        return BinOperation { lhs, rhs, op }.into();
    };
    exec(lhs.clone(), rhs.clone()).into()
}

#[cfg(test)]
mod tests {
    use crate::{Code, Interpreter, variable::Variable};

    #[test]
    fn shifts_wrap_shift_counts() {
        assert_eq!(parse_and_exec("45 << 64"), Variable::Int(45));
        assert_eq!(
            parse_and_exec("45 >> 90"),
            Variable::Int(45_i64.wrapping_shr(90))
        );
    }

    fn parse_and_exec(script: &str) -> Variable {
        Code::parse(&Interpreter::without_stdlib(), script)
            .expect("script should parse")
            .exec()
            .expect("shift should execute")
    }
}
