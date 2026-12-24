use crate::{
    Error, Interpreter,
    errors::{
        ErrorWithRange, NotAFunction, UnknownFunctionParameters, WrongArgument,
        WrongNumberOfArguments,
    },
    function::{Function as VarFunc, Param, Params},
    instruction::{
        BaseInstruction, Exec, ExecResult, Instruction, InstructionWithRange, Recreate,
        local_variable::LocalVariables, panic::Panic, parsing_context::ParsingContext,
        tuple::Tuple,
    },
    range_from_pest_span,
    variable::{ReturnType, Type, Typed, Variable},
};
use pest::iterators::Pair;
use simplesl_parser::Rule;
use std::{iter::zip, ops::Range, sync::Arc};

#[derive(Debug)]
pub struct FunctionCall {
    pub function: Instruction,
    pub args: Instruction,
}

impl FunctionCall {
    pub fn create_instruction(
        function: InstructionWithRange,
        args: Pair<Rule>,
        parsing_context: &ParsingContext,
        errors: &mut Vec<ErrorWithRange>,
    ) -> Instruction {
        let args_span = range_from_pest_span(&args.as_span());
        let args = args
            .into_inner()
            .map(|pair| InstructionWithRange::new_expression(pair, parsing_context, errors))
            .collect::<Box<_>>();

        let ident = parsing_context.slice(function.range.clone()).into();
        if let Some(Variable::Function(function2)) = function.instruction.downcast_ref::<Variable>()
        {
            check_args_with_params(
                args_span.clone(),
                function.range.clone(),
                &ident,
                &function2.params,
                &args,
                parsing_context,
                errors,
            );
        } else {
            let f_type = function.return_type();
            if f_type.is_never() {
                let args = args.into_iter().map(|arg| arg.instruction).collect();
                let args = Tuple { elements: args }.into();
                return Self {
                    function: function.instruction,
                    args,
                }
                .into();
            }
            if !f_type.is_function() {
                let error = NotAFunction {
                    ins: ident.clone(),
                    value_type: f_type,
                }
                .into();
                let range = function.range;
                errors.push(ErrorWithRange { error, range });
                return Panic.into();
            }
            let Some(params) = f_type.params() else {
                let error = UnknownFunctionParameters {
                    ident,
                    function_type: f_type.clone(),
                }
                .into();
                let span = function.range;
                errors.push(ErrorWithRange { error, range: span });
                let args = Tuple {
                    elements: [].into(),
                }
                .into();
                return Self {
                    function: function.instruction,
                    args,
                }
                .into();
            };
            let param_names = f_type
                .param_names()
                .unwrap_or_else(|| std::iter::repeat_n(None, params.len()).collect());
            let params = params
                .iter()
                .enumerate()
                .map(|(i, var_type)| Param {
                    name: param_names
                        .get(i)
                        .and_then(Clone::clone)
                        .unwrap_or_else(|| format!("#{i}").into()),
                    var_type: var_type.clone(),
                })
                .collect();
            check_args_with_params(
                args_span,
                function.range.clone(),
                &ident,
                &Params(params),
                &args,
                parsing_context,
                errors,
            );
        }
        let args = args.into_iter().map(|arg| arg.instruction).collect();
        let args = Tuple { elements: args }.into();
        Self {
            function: function.instruction,
            args,
        }
        .into()
    }
    pub fn create_from_variables(
        function: Arc<VarFunc>,
        args: Arc<[Variable]>,
    ) -> Result<Instruction, Error> {
        if function.params.len() != args.len() {
            return Err(WrongNumberOfArguments {
                function: function
                    .ident
                    .clone()
                    .unwrap_or_else(|| Arc::from("function")),
                expected_arguments: function.params.len(),
                given_arguments: args.len(),
                function_range: None,
            }
            .into());
        }
        for (arg, param) in zip(args.iter(), function.params.iter()) {
            let arg_type = arg.as_type();
            if !arg_type.matches(&param.var_type) {
                return Err(WrongArgument {
                    function: function
                        .ident
                        .clone()
                        .unwrap_or_else(|| Arc::from("function")),
                    param: param.clone(),
                    given: arg.to_string().into(),
                    given_type: arg_type,
                    function_range: None,
                }
                .into());
            }
        }
        let function = Variable::Function(function.clone()).into();
        let args = Variable::Tuple(args).into();
        Ok(FunctionCall { function, args }.into())
    }
}

impl BaseInstruction for FunctionCall {}

impl Exec for FunctionCall {
    fn exec(&self, interpreter: &mut Interpreter) -> ExecResult {
        let function = self.function.exec(interpreter)?.into_function().unwrap();
        let args = self.args.exec(interpreter)?.into_tuple().unwrap();
        Ok(function.exec(&args)?)
    }
}

impl Recreate for FunctionCall {
    fn recreate(&self, local_variables: &mut LocalVariables) -> Instruction {
        let function = self.function.recreate(local_variables);
        let args = self.args.recreate(local_variables);
        Self { function, args }.into()
    }
}

impl ReturnType for FunctionCall {
    fn return_type(&self) -> Type {
        self.function
            .return_type()
            .return_type()
            .unwrap_or(Type::Never)
    }
}

fn check_args_with_params(
    argument_range: Range<usize>,
    function_range: Range<usize>,
    ident: &Arc<str>,
    params: &Params,
    args: &[InstructionWithRange],
    parsing_context: &ParsingContext,
    errors: &mut Vec<ErrorWithRange>,
) {
    if params.len() != args.len() {
        let error = WrongNumberOfArguments {
            function: ident.clone(),
            expected_arguments: params.len(),
            given_arguments: args.len(),
            function_range: Some(function_range.clone()),
        }
        .into();
        errors.push(ErrorWithRange {
            error,
            range: argument_range,
        });
    }
    for (arg, param) in zip(args, params.iter()) {
        let arg_type = arg.return_type();
        if !arg_type.matches(&param.var_type) {
            let range = arg.range.clone();
            let given = parsing_context.slice(range.clone()).into();
            let error = WrongArgument {
                function: ident.clone(),
                param: param.clone(),
                given,
                given_type: arg_type,
                function_range: Some(function_range.clone()),
            }
            .into();
            errors.push(ErrorWithRange { error, range });
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Code, Error, Interpreter};

    #[test]
    fn named_function_type_parameter_is_used_in_argument_error() {
        let script = "f: (value: string) -> int = (actual: string) -> int { return 1 }\nf(45)";
        let error = Code::parse(&Interpreter::without_stdlib(), script)
            .expect_err("int is not a valid argument for f")
            .errors
            .remove(0)
            .error;

        let Error::WrongArgument(error) = error else {
            panic!("expected a wrong-argument diagnostic, got {error:?}");
        };
        assert_eq!(error.param.name.as_ref(), "value");
    }

    #[test]
    fn stdlib_function_type_preserves_parameter_name() {
        let error = Code::parse(&Interpreter::with_stdlib(), "std.len(45)")
            .expect_err("int is not a valid argument for std.len")
            .errors
            .remove(0)
            .error;

        let Error::WrongArgument(error) = error else {
            panic!("expected a wrong-argument diagnostic");
        };
        assert_eq!(error.param.name.as_ref(), "variable");
    }

    #[test]
    fn language_function_preserves_parameter_name() {
        let script = "(value: string) -> int { return 1 }(45)";
        let error = Code::parse(&Interpreter::without_stdlib(), script)
            .expect_err("int is not a valid argument for the function")
            .errors
            .remove(0)
            .error;

        let Error::WrongArgument(error) = error else {
            panic!("expected a wrong-argument diagnostic");
        };
        assert_eq!(error.param.name.as_ref(), "value");
    }

    #[test]
    fn never_typed_expression_does_not_cause_cascading_type_errors() {
        for script in [
            "1() && true",
            "1().field",
            "1().0",
            "if 1() {}",
            "for value in 1() { break }",
            "1()(true)",
            "\"x\"[1()]",
            "!1()",
            "f: (value: int) -> int = (value: int) -> int { return value }\nf(1())",
        ] {
            let errors = Code::parse(&Interpreter::without_stdlib(), script)
                .expect_err("the invalid callee should still be reported")
                .errors;
            assert_eq!(errors.len(), 1, "{script}: {errors:?}");
            assert!(
                matches!(&errors[0].error, Error::NotAFunction(_)),
                "{script}: {:?}",
                errors[0].error
            );
        }
    }
}
