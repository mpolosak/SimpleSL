use crate::{
    self as simplesl, BinOperator, Interpreter,
    errors::{ErrorWithRange, InvalidBinaryOperation},
    instruction::{
        BaseInstruction, Exec, ExecResult, Instruction, InstructionWithRange, Recreate,
        bin_op::filter::Filter, local_variable::LocalVariables,
    },
    range_from_2_ranges,
    variable::{Array, ReturnType, Type, Typed, Variable},
};
use simplesl_macros::{var, var_type};

#[derive(Debug)]
pub struct Partition {
    lhs: Instruction,
    rhs: Instruction,
}

impl Partition {
    pub fn create_instruction(
        lhs: InstructionWithRange,
        rhs: InstructionWithRange,
        errors: &mut Vec<ErrorWithRange>,
    ) -> Instruction {
        let lhs_type = lhs.return_type();
        let rhs_type = rhs.return_type();
        if !Filter::can_be_used(&lhs_type, &rhs_type) {
            let error = InvalidBinaryOperation {
                lhs: lhs_type,
                op: BinOperator::Partition,
                rhs: rhs_type,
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

    fn calc(iter: Variable, function: Variable) -> ExecResult {
        let (Variable::Function(iter), Variable::Function(function)) = (&iter, &function) else {
            unreachable!("Tried to do {iter} \\ {function}")
        };
        let mut left = Vec::new();
        let mut right = Vec::new();
        while let Variable::Tagged(tagged) = iter.exec(&[])? {
            if tagged.tag.as_ref() == "None" {
                break;
            }
            let element = tagged.payload.clone().unwrap();
            if let Variable::Bool(true) = function.exec(std::slice::from_ref(&element))? {
                left.push(element)
            } else {
                right.push(element)
            };
        }

        let element_type = iter.as_type().iter_element().unwrap();
        let element_type2 = element_type.clone();
        let left = Array {
            element_type,
            elements: left.into(),
        };
        let right = Array {
            element_type: element_type2,
            elements: right.into(),
        };

        Ok(var!((left, right)))
    }

    pub fn return_type(var_type: Type) -> Type {
        let element_type = var_type.iter_element().unwrap();
        let element_type2 = element_type.clone();
        var_type!(([element_type], [element_type2]))
    }
}

impl BaseInstruction for Partition {}

impl Exec for Partition {
    fn exec(&self, interpreter: &mut Interpreter) -> ExecResult {
        let iter = self.lhs.exec(interpreter)?;
        let function = self.rhs.exec(interpreter)?;
        Self::calc(iter, function)
    }
}

impl Recreate for Partition {
    fn recreate(&self, local_variables: &mut LocalVariables) -> Instruction {
        Self {
            lhs: self.lhs.recreate(local_variables),
            rhs: self.rhs.recreate(local_variables),
        }
        .into()
    }
}

impl ReturnType for Partition {
    fn return_type(&self) -> Type {
        Self::return_type(self.lhs.return_type())
    }
}

#[cfg(test)]
mod tests {
    use crate::{self as simplesl, Code, Interpreter, variable::Variable};
    use simplesl_macros::var;

    #[test]
    fn partitions_iterator() {
        assert_eq!(
            parse_and_exec(
                "is_even := (value: int) -> bool { return value % 2 == 0 };
                [1, 2, 3, 4]~ \\ is_even"
            ),
            var!(([2, 4], [1, 3]))
        );
    }

    fn parse_and_exec(script: &str) -> Variable {
        Code::parse(&Interpreter::without_stdlib(), script)
            .unwrap()
            .exec()
            .unwrap()
    }
}
