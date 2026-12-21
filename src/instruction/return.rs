use super::{local_variable::LocalVariables, ExecStop, Instruction};
use crate::{
    errors::{ErrorWithRange, WrongReturn},
    instruction::{panic::Panic, parsing_context::ParsingContext, BaseInstruction, Exec, Recreate},
    range_from_pest_span,
    variable::{ReturnType, Type, Variable},
    Error,
};
use pest::iterators::Pair;
use simplesl_parser::Rule;

#[derive(Debug)]
pub struct Return(pub Instruction);

impl Return {
    pub fn create_instruction(
        pair: Pair<Rule>,
        parsing_context: &mut ParsingContext,
        errors: &mut Vec<ErrorWithRange>,
    ) -> Instruction {
        let Some(function) = parsing_context.local_variables.function().cloned() else {
            let error = Error::ReturnOutsideFunction;
            let span = range_from_pest_span(&pair.as_span());
            errors.push(ErrorWithRange { error, range: span });
            return Panic.into();
        };
        let span = pair.as_span();
        let instruction = if let Some(pair) = pair.into_inner().next() {
            Instruction::new(pair, parsing_context, errors)
        } else {
            Variable::none().into()
        };
        let returned = instruction.return_type();
        if !returned.matches(function.return_type()) {
            let error = WrongReturn {
                function_name: function.name(),
                function_return_type: function.return_type().clone(),
                returned,
                function_return_type_range: function.return_type_range(),
            }
            .into();
            let span = range_from_pest_span(&span);
            errors.push(ErrorWithRange { error, range: span });
        }
        Self(instruction).into()
    }
}

impl BaseInstruction for Return {}

impl Exec for Return {
    fn exec(&self, interpreter: &mut crate::Interpreter) -> super::ExecResult {
        let variable = self.0.exec(interpreter)?;
        Err(ExecStop::Return(variable))
    }
}

impl Recreate for Return {
    fn recreate(&self, local_variables: &mut LocalVariables) -> Instruction {
        let instruction = self.0.recreate(local_variables);
        Self(instruction).into()
    }
}

impl ReturnType for Return {
    fn return_type(&self) -> Type {
        Type::Never
    }
}
