use super::{ExecResult, Instruction, InstructionWithRange, local_variable::LocalVariables};
use crate::{
    Interpreter,
    errors::{ErrorWithRange, InvalidFieldAccess, MissingStructField},
    instruction::{BaseInstruction, Exec, Recreate, parsing_context::ParsingContext},
    range_from_pest_span,
    variable::{ReturnType, Type, Variable},
};
use pest::iterators::Pair;
use simplesl_parser::Rule;
use std::sync::Arc;

#[derive(Debug)]
pub struct FieldAccess {
    instruction: Instruction,
    ident: Arc<str>,
}

impl FieldAccess {
    pub fn create_instruction(
        instruction: InstructionWithRange,
        op: Pair<Rule>,
        parsing_context: &ParsingContext,
        errors: &mut Vec<ErrorWithRange>,
    ) -> Instruction {
        let return_type = instruction.return_type();
        if !return_type.is_never() && !return_type.is_struct() {
            let range = instruction.range.clone();
            let ins = parsing_context.slice(range.clone()).into();
            let error = InvalidFieldAccess {
                ins,
                var_type: return_type.clone(),
            }
            .into();
            errors.push(ErrorWithRange { error, range });
        }
        let pair = op.into_inner().next().unwrap();
        let field_range = range_from_pest_span(&pair.as_span());
        let ident = Arc::from(pair.as_str());

        if !return_type.is_never() && return_type.is_struct() && !return_type.has_field(&ident) {
            let struct_range = instruction.range;
            let struct_ident = parsing_context.slice(struct_range.clone()).into();
            let error = MissingStructField {
                struct_ident,
                field_ident: ident.clone(),
                struct_type: return_type,
                struct_range: struct_range.clone(),
                field_range: field_range.clone(),
            }
            .into();
            errors.push(ErrorWithRange {
                error,
                range: field_range,
            });
        }
        Self {
            instruction: instruction.instruction,
            ident,
        }
        .into()
    }
}

impl BaseInstruction for FieldAccess {}

impl Exec for FieldAccess {
    fn exec(&self, interpreter: &mut Interpreter) -> ExecResult {
        let var = self.instruction.exec(interpreter)?.into_struct().unwrap();
        Ok(var.get(&self.ident).unwrap().clone())
    }
}

impl Recreate for FieldAccess {
    fn recreate(&self, local_variables: &mut LocalVariables) -> Instruction {
        let instruction = self.instruction.recreate(local_variables);
        if let Some(var) = instruction.downcast_ref::<Variable>() {
            let s = var.clone().into_struct().unwrap();
            return s.get(&self.ident).unwrap().clone().into();
        }
        Self {
            instruction,
            ident: self.ident.clone(),
        }
        .into()
    }
}

impl ReturnType for FieldAccess {
    fn return_type(&self) -> Type {
        self.instruction
            .return_type()
            .field_type(&self.ident)
            .unwrap_or(Type::Never)
    }
}
