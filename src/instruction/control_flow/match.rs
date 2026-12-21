use super::match_arm::MatchArm;
use crate::{
    errors::{ErrorWithRange, MatchNotCovered},
    instruction::{
        local_variable::LocalVariables, parsing_context::ParsingContext, BaseInstruction, Exec,
        ExecResult, Instruction, Recreate,
    },
    interpreter::Interpreter,
    range_from_pest_span,
    variable::{ReturnType, Type},
};
use pest::iterators::Pair;
use simplesl_parser::Rule;

#[derive(Debug)]
pub struct Match {
    pub expression: Instruction,
    pub arms: Box<[MatchArm]>,
}

impl Match {
    pub fn create_instruction(
        pair: Pair<Rule>,
        parsing_context: &mut ParsingContext,
        errors: &mut Vec<ErrorWithRange>,
    ) -> Instruction {
        let mut inner = pair.into_inner();
        let pair = inner.next().unwrap();
        let span = pair.as_span();
        let expression = Instruction::new(pair, parsing_context, errors);
        let var_type = expression.return_type();
        let arms = inner
            .map(|pair| MatchArm::new(pair, parsing_context, &var_type, errors))
            .collect::<Box<[MatchArm]>>();
        let result = Self { expression, arms };
        let uncovered_types = result.uncovered_types(&var_type);
        if !uncovered_types.is_empty() {
            let error = MatchNotCovered {
                checked_type: var_type.clone(),
                uncovered_types,
            }
            .into();
            let span = range_from_pest_span(&span);
            errors.push(ErrorWithRange { error, range: span });
        }
        result.into()
    }

    fn uncovered_types(&self, checked_type: &Type) -> Vec<Type> {
        if let Type::Multi(types) = checked_type {
            return types
                .iter()
                .flat_map(|var_type| self.uncovered_types(var_type))
                .collect();
        }
        if self
            .arms
            .iter()
            .any(|arm| arm.is_covering_type(checked_type))
        {
            Vec::new()
        } else {
            vec![checked_type.clone()]
        }
    }
}

impl BaseInstruction for Match {}

impl Exec for Match {
    fn exec(&self, interpreter: &mut Interpreter) -> ExecResult {
        let variable = self.expression.exec(interpreter)?;
        for arm in self.arms.iter() {
            if arm.covers(&variable, interpreter)? {
                return arm.exec(variable, interpreter);
            }
        }
        panic!()
    }
}

impl Recreate for Match {
    fn recreate(&self, local_variables: &mut LocalVariables) -> Instruction {
        let expression = self.expression.recreate(local_variables);
        let arms = self
            .arms
            .iter()
            .map(|arm| arm.recreate(local_variables))
            .collect();
        Self { expression, arms }.into()
    }
}

impl ReturnType for Match {
    fn return_type(&self) -> Type {
        self.arms
            .iter()
            .map(ReturnType::return_type)
            .reduce(Type::concat)
            .expect("match statement without arms")
    }
}
