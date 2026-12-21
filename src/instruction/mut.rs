use super::{
    Exec, ExecResult, Instruction, InstructionWithRange, Recreate, local_variable::LocalVariables,
};
use crate::{
    Interpreter,
    errors::{ErrorWithRange, InvalidMutInitialization},
    instruction::{BaseInstruction, parsing_context::ParsingContext},
    range_from_pest_span,
    variable::{self, ReturnType, Type},
};
use pest::iterators::Pair;
use simplesl_parser::Rule;

#[derive(Debug)]
pub struct Mut {
    var_type: Type,
    instruction: Instruction,
}

impl BaseInstruction for Mut {}

impl Mut {
    pub fn create_instruction(
        op: Pair<Rule>,
        rhs: InstructionWithRange,
        parsing_context: &ParsingContext,
        errors: &mut Vec<ErrorWithRange>,
    ) -> Instruction {
        let mut inner = op.into_inner();
        let Some(type_pair) = inner.next() else {
            return Mut {
                var_type: rhs.return_type(),
                instruction: rhs.instruction,
            }
            .into();
        };
        let declared_range = range_from_pest_span(&type_pair.as_span());
        let var_type = Type::from(type_pair);
        let instruction_return_type = rhs.return_type();
        if !instruction_return_type.matches(&var_type) {
            let range = rhs.range;
            let given = parsing_context.slice(range.clone()).into();
            let error = InvalidMutInitialization {
                declared: var_type.clone(),
                given,
                given_type: instruction_return_type,
                declared_range,
            }
            .into();
            errors.push(ErrorWithRange { error, range });
        }
        Mut {
            var_type,
            instruction: rhs.instruction,
        }
        .into()
    }
}

impl Exec for Mut {
    fn exec(&self, interpreter: &mut Interpreter) -> ExecResult {
        let variable = self.instruction.exec(interpreter)?.into();
        Ok(variable::Mut {
            var_type: self.var_type.clone(),
            variable,
        }
        .into())
    }
}

impl Recreate for Mut {
    fn recreate(&self, local_variables: &mut LocalVariables) -> Instruction {
        let instruction = self.instruction.recreate(local_variables);
        Mut {
            var_type: self.var_type.clone(),
            instruction,
        }
        .into()
    }
}

impl ReturnType for Mut {
    fn return_type(&self) -> Type {
        Type::Mut(self.var_type.clone().into())
    }
}
