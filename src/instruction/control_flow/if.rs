use crate::{
    errors::{ErrorWithRange, InvalidCondition},
    instruction::{
        BaseInstruction, Exec, ExecResult, Instruction, Recreate, local_variable::LocalVariables,
        parsing_context::ParsingContext, recreate_instructions, set::ConditionSet,
    },
    interpreter::Interpreter,
    range_from_pest_span,
    variable::{ReturnType, Type, Variable},
};
use pest::iterators::Pair;
use simplesl_parser::Rule;

#[derive(Debug)]
pub struct If {
    pub conditions: Box<[Instruction]>,
    pub if_true: Instruction,
    pub else_instruction: Instruction,
}

impl If {
    pub fn create(
        pair: Pair<Rule>,
        parsing_context: &mut ParsingContext,
        errors: &mut Vec<ErrorWithRange>,
    ) -> Self {
        let mut inner = pair.into_inner();
        let (conditions, if_true) = {
            let mut local_variables = parsing_context.create_layer();
            let conditions_pair = inner.next().unwrap();
            let conditions = conditions_pair
                .into_inner()
                .map(|pair| {
                    if pair.as_rule() == Rule::set_expr {
                        return ConditionSet::create(pair, &mut local_variables, errors).into();
                    }
                    let condition_str = pair.as_str().into();
                    let span = pair.as_span();
                    let condition = Instruction::new(pair, &mut local_variables, errors);
                    let return_type = condition.return_type();
                    if !return_type.is_never() && return_type != Type::Bool {
                        let span = range_from_pest_span(&span);
                        let error = InvalidCondition {
                            ins: condition_str,
                            var_type: return_type,
                        }
                        .into();
                        errors.push(ErrorWithRange { error, range: span });
                    }
                    condition
                })
                .collect();

            let true_pair = inner.next().unwrap();
            let if_true = Instruction::new(true_pair, &mut local_variables, errors);
            (conditions, if_true)
        };
        let if_false = inner.next().map_or_else(
            || Variable::none().into(),
            |pair| Instruction::new(pair, parsing_context, errors),
        );
        Self {
            conditions,
            if_true,
            else_instruction: if_false,
        }
    }
}

impl BaseInstruction for If {}

impl Exec for If {
    fn exec(&self, interpreter: &mut Interpreter) -> ExecResult {
        let mut interpreter2 = interpreter.create_layer();
        for condition in self.conditions.iter() {
            if let Variable::Bool(false) = condition.exec(&mut interpreter2)? {
                return self.else_instruction.exec(interpreter);
            }
        }
        self.if_true.exec(&mut interpreter2)
    }
}

impl Recreate for If {
    fn recreate(&self, local_variables: &mut LocalVariables) -> Instruction {
        let (conditions, if_true) = {
            let mut local_variables = local_variables.create_layer();
            let conditions = recreate_instructions(&self.conditions, &mut local_variables);
            let if_true = self.if_true.recreate(&mut local_variables);
            (conditions, if_true)
        };
        let if_false = self.else_instruction.recreate(local_variables);
        Self {
            conditions,
            if_true,
            else_instruction: if_false,
        }
        .into()
    }
}

impl ReturnType for If {
    fn return_type(&self) -> Type {
        let true_return_type = self.if_true.return_type();
        let false_return_type = self.else_instruction.return_type();
        true_return_type | false_return_type
    }
}

#[cfg(test)]
mod tests {
    use crate::{Code, Interpreter};

    #[test]
    fn control_flow_bodies_require_blocks() {
        let interpreter = Interpreter::without_stdlib();
        for script in [
            "if true {}",
            "if false {} else {}",
            "if false {} else if true {}",
            "loop { break }",
            "while false {}",
            "for value in [1]~ {}",
        ] {
            assert!(Code::parse(&interpreter, script).is_ok(), "{script}");
        }

        for script in [
            "if true 1",
            "if true {} else 1",
            "loop break",
            "while false break",
            "for value in [1]~ break",
        ] {
            assert!(Code::parse(&interpreter, script).is_err(), "{script}");
        }
    }
}
