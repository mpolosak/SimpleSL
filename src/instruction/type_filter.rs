use super::{Exec, ExecResult, Instruction, Recreate, local_variable::LocalVariables};
use crate::{
    self as simplesl, Code,
    errors::{ErrorWithRange, InvalidTypeFilter},
    instruction::{BaseInstruction, InstructionWithRange},
    interpreter::Interpreter,
    range_from_pest_span,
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
        op: Pair<Rule>,
        errors: &mut Vec<ErrorWithRange>,
    ) -> Instruction {
        let InstructionWithRange {
            instruction: iterator,
            range: span,
        } = iterator;
        let iterator_type = iterator.return_type();
        let mut inner = op.clone().into_inner();
        let var_type_pair = inner.next().unwrap();
        let var_type_range = range_from_pest_span(&var_type_pair.as_span());
        let var_type = Type::from(var_type_pair);
        if !iterator_type.is_iterator() {
            let error = InvalidTypeFilter {
                iterator_type,
                filter_type: var_type.clone(),
                filter_type_range: var_type_range,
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
