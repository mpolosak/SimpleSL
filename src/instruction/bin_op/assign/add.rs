use crate::{
    BinOperator, Interpreter,
    errors::{ErrorWithRange, InvalidBinaryOperation},
    instruction::{
        BaseInstruction, Exec, ExecResult, InstructionWithRange,
        bin_op::{add::Add, assign::concat::AssignConcat},
    },
    range_from_2_ranges,
};
use crate::{
    instruction::Instruction,
    variable::{ReturnType, Type},
};

#[derive(Debug)]
pub struct AssignAdd {
    pub lhs: Instruction,
    pub rhs: Instruction,
}

impl BaseInstruction for AssignAdd {}

impl AssignAdd {
    pub fn create_instruction(
        lhs: InstructionWithRange,
        rhs: InstructionWithRange,
        errors: &mut Vec<ErrorWithRange>,
    ) -> Instruction {
        let lhs_rt = lhs.return_type();
        let rhs_rt = rhs.return_type();
        if rhs_rt.is_array() {
            return AssignConcat::create_instruction(lhs, rhs, errors);
        }
        if !Self::can_be_used(&lhs_rt, &rhs_rt) {
            let error = InvalidBinaryOperation {
                lhs: lhs_rt,
                op: BinOperator::AssignAdd,
                rhs: rhs_rt,
            }
            .into();
            let span = range_from_2_ranges(&lhs.range, &rhs.range);
            errors.push(ErrorWithRange { error, range: span });
        }
        Self {
            lhs: lhs.instruction,
            rhs: rhs.instruction,
        }
        .into()
    }

    fn can_be_used(lhs: &Type, rhs: &Type) -> bool {
        if lhs.is_never() {
            return true;
        }
        let Some(element) = lhs.mut_element_type() else {
            return false;
        };
        Add::can_be_used(element.clone(), rhs.clone())
    }
}

impl Exec for AssignAdd {
    fn exec(&self, interpreter: &mut Interpreter) -> ExecResult {
        let lhs = self.lhs.exec(interpreter)?;
        let rhs = self.rhs.exec(interpreter)?;
        let lhs = lhs.into_mut().unwrap();
        let mut lhs = lhs.variable.write().unwrap();
        *lhs = lhs.clone() + rhs;
        Ok(lhs.clone())
    }
}

impl ReturnType for AssignAdd {
    fn return_type(&self) -> Type {
        self.rhs.return_type()
    }
}
