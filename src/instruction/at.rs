use super::{ExecResult, Instruction, InstructionWithRange, local_variable::LocalVariables};
use crate::{
    Interpreter,
    errors::{ErrorWithRange, InvalidIndexOperand, InvalidIndexType},
    instruction::{BaseInstruction, Exec, Recreate, parsing_context::ParsingContext},
    stdlib::operators::at,
    variable::{ReturnType, Type},
};
use pest::iterators::Pair;
use simplesl_parser::Rule;

#[derive(Debug)]
struct At {
    instruction: Instruction,
    index: Instruction,
}

pub fn create(
    instruction: InstructionWithRange,
    index: Pair<Rule>,
    parsing_context: &ParsingContext,
    errors: &mut Vec<ErrorWithRange>,
) -> Instruction {
    let pair = index.into_inner().next().unwrap();
    let index = InstructionWithRange::new_expression(pair, parsing_context, errors);
    let operand_range = instruction.range.clone();
    let operand = parsing_context.slice(operand_range.clone()).into();
    let instruction_return_type = instruction.return_type();
    if !instruction_return_type.can_be_indexed() {
        let error = InvalidIndexOperand {
            ins: operand,
            var_type: instruction_return_type,
        }
        .into();
        errors.push(ErrorWithRange {
            error,
            range: operand_range,
        });
    }
    if !index.return_type().matches(&Type::Int) {
        let range = index.range.clone();
        let ins = parsing_context.slice(range.clone()).into();
        let error = InvalidIndexType {
            ins,
            given_type: index.return_type(),
            index_range: range.clone(),
            operand_range: Some(instruction.range.clone()),
        }
        .into();
        errors.push(ErrorWithRange { error, range });
    }
    At {
        instruction: instruction.instruction,
        index: index.instruction,
    }
    .into()
}

impl BaseInstruction for At {}

impl Exec for At {
    fn exec(&self, interpreter: &mut Interpreter) -> ExecResult {
        let variable = self.instruction.exec(interpreter)?;
        let index = self.index.exec(interpreter)?.into_int().unwrap();
        Ok(at(&variable, index)?)
    }
}

impl Recreate for At {
    fn recreate(&self, local_variables: &mut LocalVariables) -> Instruction {
        let instruction = self.instruction.recreate(local_variables);
        let index = self.index.recreate(local_variables);
        Self { instruction, index }.into()
    }
}

impl ReturnType for At {
    fn return_type(&self) -> Type {
        self.instruction
            .return_type()
            .index_result()
            .unwrap_or(Type::Never)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        self as simplesl, Code, Error, ExecError, Interpreter,
        errors::{InvalidIndexOperand, InvalidIndexType},
        variable::Variable,
    };
    use simplesl_macros::var_type;

    #[test]
    fn index_array() {
        assert_eq!(
            parse_and_exec("[45, 5.5, false][2]"),
            Ok(Variable::Bool(false))
        )
    }

    #[test]
    fn index_array_negative_index() {
        assert_eq!(
            parse_and_exec("[45, 5.5, false][-1]"),
            Ok(Variable::Bool(false))
        )
    }

    #[test]
    fn index_string() {
        assert_eq!(
            parse_and_exec(r#""żaba🐸"[2]"#),
            Ok(Variable::String("b".into()))
        )
    }

    #[test]
    fn index_string_negative_index() {
        assert_eq!(
            parse_and_exec(r#""żaba🐸"[-1]"#),
            Ok(Variable::String("🐸".into()))
        )
    }

    #[test]
    fn index_array_out_of_bounds() {
        assert_eq!(
            parse_and_exec("[45, 5.5, false][3]"),
            Err(ExecError::IndexOutOfBounds)
        )
    }

    #[test]
    fn index_array_negative_index_out_of_bounds() {
        assert_eq!(
            parse_and_exec("[45, 5.5, false][-4]"),
            Err(ExecError::IndexOutOfBounds)
        )
    }

    #[test]
    fn index_string_out_of_bounds() {
        assert_eq!(
            parse_and_exec(r#""żaba🐸"[5]"#),
            Err(ExecError::IndexOutOfBounds)
        )
    }

    #[test]
    fn index_string_negative_index_out_of_bounds() {
        assert_eq!(
            parse_and_exec(r#""żaba🐸"[-6]"#),
            Err(ExecError::IndexOutOfBounds)
        )
    }

    #[test]
    fn at_rejects_indexing_with_float() {
        assert_eq!(
            parse_unwrap_first_error("[45, 5.5, false][2.5]"),
            InvalidIndexType {
                ins: "2.5".into(),
                given_type: var_type!(float),
                index_range: 17..20,
                operand_range: Some(0..16),
            }
            .into()
        )
    }

    #[test]
    fn at_rejects_indexing_into_tuple() {
        assert_eq!(
            parse_unwrap_first_error("(45, 5.5, false)[2]"),
            InvalidIndexOperand {
                ins: "(45, 5.5, false)".into(),
                var_type: var_type!((int, float, bool)),
            }
            .into()
        )
    }

    #[test]
    fn at_rejects_indexing_into_bool_with_none() {
        assert_eq!(
            parse_unwrap_errors("true[#None]"),
            vec![
                InvalidIndexOperand {
                    ins: "true".into(),
                    var_type: var_type!(bool),
                }
                .into(),
                InvalidIndexType {
                    ins: "#None".into(),
                    given_type: crate::variable::Type::none(),
                    index_range: 5..10,
                    operand_range: Some(0..4),
                }
                .into()
            ]
        )
    }

    #[test]
    fn at() {
        assert_eq!(
            parse_unwrap_errors("(45, 4.5)[0][0]"),
            vec![
                InvalidIndexOperand {
                    ins: "(45, 4.5)".into(),
                    var_type: var_type!((int, float)),
                }
                .into()
            ]
        );
        assert_eq!(
            parse_unwrap_errors("(45, 4.5)[0][0.0]"),
            vec![
                InvalidIndexOperand {
                    ins: "(45, 4.5)".into(),
                    var_type: var_type!((int, float)),
                }
                .into(),
                InvalidIndexType {
                    ins: "0.0".into(),
                    given_type: var_type!(float),
                    index_range: 13..16,
                    operand_range: Some(0..12),
                }
                .into()
            ]
        )
    }

    fn parse_and_exec(script: &str) -> Result<Variable, ExecError> {
        Code::parse(&Interpreter::without_stdlib(), script)
            .unwrap()
            .exec()
    }

    fn parse_unwrap_first_error(script: &str) -> Error {
        parse_unwrap_errors(script).swap_remove(0)
    }

    fn parse_unwrap_errors(script: &str) -> Vec<Error> {
        Code::parse(&Interpreter::without_stdlib(), script)
            .unwrap_err()
            .errors
            .into_iter()
            .map(|e| e.error)
            .collect()
    }
}
