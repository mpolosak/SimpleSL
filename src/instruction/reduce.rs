pub mod bit;
pub mod bool_reduce;
pub mod collect;
pub mod product;
pub mod sum;
use crate::{
    self as simplesl,
    errors::{CannotReduce, ErrorWithRange, InvalidReduceFunction},
    instruction::{
        Instruction, InstructionWithRange, function::call::FunctionCall,
        parsing_context::ParsingContext, tuple::Tuple,
    },
    stdlib::operators::REDUCE,
    variable::{ReturnType, Type, Variable},
};
use pest::iterators::Pair;
use simplesl_macros::var_type;
use simplesl_parser::Rule;
use std::sync::Arc;

pub fn create_instruction(
    iter: InstructionWithRange,
    initial_value: Pair<Rule>,
    function: InstructionWithRange,
    parsing_context: &ParsingContext,
    errors: &mut Vec<ErrorWithRange>,
) -> Instruction {
    let initial_value =
        InstructionWithRange::new_expression(initial_value, parsing_context, errors);
    let iter_type = iter.return_type();
    let element_type = if iter_type.is_never() {
        Type::Never
    } else {
        iter_type.iter_element().unwrap_or_else(|| {
            let range = iter.range.clone();
            let str = parsing_context.slice(range.clone()).into();
            let error = CannotReduce {
                str,
                var_type: iter_type.clone(),
            }
            .into();
            errors.push(ErrorWithRange { error, range });
            Type::Never
        })
    };
    let function_return_type = function.return_type();
    let function_result_type = function_return_type.return_type();
    let return_type = function_result_type.clone().unwrap_or_else(|| {
        if function_return_type.is_never() {
            return Type::Never;
        }
        let element_type = element_type.clone();
        let error = InvalidReduceFunction {
            given_type: function_return_type.clone(),
            expected_type: var_type!((any, element_type)->any),
        }
        .into();
        let range = function.range.clone();
        errors.push(ErrorWithRange { error, range });
        Type::Never
    });
    let acc_type = initial_value.return_type() | element_type.clone() | return_type.clone();
    let expected_function = var_type!((acc_type, element_type)->return_type);
    if function_result_type.is_some()
        && !function_return_type.is_never()
        && !function_return_type.matches(&expected_function)
    {
        let error = InvalidReduceFunction {
            given_type: function_return_type.clone(),
            expected_type: expected_function,
        }
        .into();
        let range = function.range;
        errors.push(ErrorWithRange { error, range });
    }

    let mut reduce = Arc::unwrap_or_clone(Variable::from(REDUCE).into_function().unwrap());
    reduce.return_type = function_result_type.unwrap_or(Type::Never);

    let args = Tuple {
        elements: [
            iter.instruction,
            initial_value.instruction,
            function.instruction,
        ]
        .into(),
    }
    .into();
    let function = Variable::from(reduce).into();

    FunctionCall { function, args }.into()
}

#[cfg(test)]
mod tests {
    use crate::{
        self as simplesl, Code, Interpreter,
        errors::{CannotReduce, InvalidReduceFunction},
        test::parse_unwrap_first_error,
        variable::Variable,
    };
    use simplesl_macros::var_type;

    #[test]
    fn reduce() {
        let interpreter = Interpreter::without_stdlib();
        assert_eq!(
            parse_unwrap_first_error("[45, 67, 13] $0 5"),
            CannotReduce {
                str: "[45, 67, 13]".into(),
                var_type: var_type!([int])
            }
            .into()
        );
        assert_eq!(
            parse_unwrap_first_error(r#""abc" $0 5"#),
            CannotReduce {
                str: r#""abc""#.into(),
                var_type: var_type!(string)
            }
            .into()
        );
        assert_eq!(
            parse_unwrap_first_error("() -> int {return 0} $0 5"),
            CannotReduce {
                str: "() -> int {return 0}".into(),
                var_type: var_type!(() -> int)
            }
            .into()
        );
        assert_eq!(
            parse_unwrap_first_error("() -> (any, any) {return (true, 0)} $0 5"),
            CannotReduce {
                str: "() -> (any, any) {return (true, 0)}".into(),
                var_type: var_type!(() -> (any, any))
            }
            .into()
        );
        assert_eq!(
            parse_unwrap_first_error("() -> #Some(int) {return #Some(0)} $0 5"),
            InvalidReduceFunction {
                given_type: var_type!(int),
                expected_type: var_type!((any, int)->any)
            }
            .into()
        );
        let expected_error = InvalidReduceFunction {
            given_type: var_type!(int),
            expected_type: var_type!((any, int)->any),
        }
        .into();
        assert_eq!(
            parse_unwrap_first_error("() -> #Some(int) {return #Some(0)} $0 5"),
            expected_error
        );
        assert_eq!(
            parse_unwrap_first_error(
                "() -> #Some(int) {return #Some(0)} $0 (a: any, b:float) -> any {}"
            ),
            InvalidReduceFunction {
                given_type: var_type!((any, float)->any),
                expected_type: var_type!((any, int)->any),
            }
            .into()
        );
        assert_eq!(
            parse_unwrap_first_error(
                "() -> #Some(int) {return #Some(0)} $0 (a: int, b: int) -> any {}"
            ),
            InvalidReduceFunction {
                given_type: var_type!((int, int)->any),
                expected_type: var_type!((any, int)->any),
            }
            .into()
        );
        let expected_error = InvalidReduceFunction {
            given_type: var_type!((int, int)->float),
            expected_type: var_type!((float|int, int)->float),
        }
        .into();
        assert_eq!(
            parse_unwrap_first_error(
                "() -> #Some(int) {return #Some(0)} $0 (a: int, b:int) -> float { return 0.5 }"
            ),
            expected_error
        );
        assert_eq!(
            Code::parse(
                &interpreter,
                "() -> #Some(int) | #None {return #None} $0 (a: int, b:int) -> int { return 0 }"
            )
            .unwrap()
            .exec(),
            Ok(Variable::Int(0))
        );
    }
}
