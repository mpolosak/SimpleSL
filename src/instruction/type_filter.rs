use super::{Exec, ExecResult, Instruction, Recreate, local_variable::LocalVariables};
use crate::{
    self as simplesl, BinOperator, Code,
    errors::{ErrorWithRange, InvalidBinaryOperation},
    instruction::{BaseInstruction, InstructionWithRange},
    interpreter::Interpreter,
    variable::{ReturnType, Type, Variable},
};
use pest::iterators::Pair;
use simplesl_macros::var_type;
use simplesl_parser::Rule;

#[derive(Debug)]
pub struct TypeFilter {
    iterator: Instruction,
    var_type: Type,
}

impl TypeFilter {
    pub fn create_instruction(
        iterator: InstructionWithRange,
        var_type: Pair<Rule>,
        errors: &mut Vec<ErrorWithRange>,
    ) -> Instruction {
        let InstructionWithRange {
            instruction: iterator,
            range: span,
        } = iterator;
        let array_type = iterator.return_type();
        let var_type = Type::from(var_type);
        if !array_type.is_iterator() {
            let error = InvalidBinaryOperation {
                lhs: array_type,
                op: BinOperator::Filter,
                rhs: var_type.clone(),
            }
            .into();
            errors.push(ErrorWithRange { error, range: span });
        }
        Self { iterator, var_type }.into()
    }
}

impl BaseInstruction for TypeFilter {}

impl Exec for TypeFilter {
    fn exec(&self, interpreter: &mut Interpreter) -> ExecResult {
        let iterator = self.iterator.exec(interpreter)?;
        let mut interpreter = interpreter.create_layer();
        interpreter.insert("iterator".into(), iterator);
        let default_value = Variable::of_type(&self.var_type).unwrap();
        interpreter.insert("default".into(), default_value);
        Ok(Code::parse(
            &interpreter,
            format!(
                "() -> (bool, {}) {{
                    for value in iterator {{
                        if value:{0} = value return (true, value);
                    }}
                    return (false, default);
                }}",
                self.var_type
            ),
        )
        .unwrap()
        .exec()?)
    }
}

impl Recreate for TypeFilter {
    fn recreate(&self, local_variables: &mut LocalVariables) -> Instruction {
        let iterator = self.iterator.recreate(local_variables);
        let var_type = self.var_type.clone();
        Self { iterator, var_type }.into()
    }
}

impl ReturnType for TypeFilter {
    fn return_type(&self) -> Type {
        let iter_type = self.var_type.clone();
        var_type!(() -> (bool, iter_type))
    }
}
