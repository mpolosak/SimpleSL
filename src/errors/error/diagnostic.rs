use super::*;
use crate::variable::{Type, r#type::ITERATOR_TYPE};
use codespan_reporting::diagnostic::{Diagnostic, Label};
use itertools::join;
use std::ops::Range;

impl Error {
    pub fn short_message(&self) -> String {
        match self {
            Error::MatchNotCovered(_) => "Match not covered".to_string(),
            Error::MissingReturn(_) => "Missing return".to_string(),
            Error::VariableDoesntExist(_) => "Undefined variable".to_string(),
            Error::Parsing(_) => "Syntax error".to_string(),
            Error::InvalidStringEscape(_) => "Invalid string escape".to_string(),
            Error::CannotBeParsed(_) => "Invalid value".to_string(),
            Error::ImportIoError(_) => "Cannot import file".to_string(),
            Error::ReturnOutsideFunction => "Return outside function".to_string(),
            Error::ContinueOutsideLoop => "Continue outside loop".to_string(),
            Error::BreakOutsideLoop => "Break outside loop".to_string(),
            Error::IntegerOverflow(_) => "Integer literal out of range".to_string(),
            Error::WrongReturn(error) => error.short_message().to_string(),
            Error::InvalidBinaryOperation(error) => error.short_message().to_string(),
            Error::InvalidTypeFilter(error) => error.short_message().to_string(),
            Error::InvalidMutInitialization(error) => error.short_message().to_string(),
            Error::InvalidArrayLength(error) => error.short_message().to_string(),
            Error::InvalidUnaryOperation(error) => error.short_message().to_string(),
            Error::UnknownFunctionParameters(error) => error.short_message().to_string(),
            Error::InvalidTupleIndex(error) => error.short_message().to_string(),
            Error::InvalidCondition(error) => error.short_message().to_string(),
            Error::MissingStructField(error) => error.short_message().to_string(),
            Error::InvalidFieldAccess(error) => error.short_message().to_string(),
            Error::InvalidIndexOperand(error) => error.short_message().to_string(),
            Error::InvalidIndexType(error) => error.short_message().to_string(),
            Error::CannotTupleAccess(error) => error.short_message().to_string(),
            Error::CannotSlice(error) => error.short_message().to_string(),
            Error::WrongNumberOfArguments(error) => error.short_message().to_string(),
            Error::WrongArgument(error) => error.short_message().to_string(),
            Error::SetPatternNotMatched(error) => error.short_message().to_string(),
            Error::ArrayPatternRequiresElse(error) => error.short_message().to_string(),
            Error::SetElseDoesNotDiverge(error) => error.short_message().to_string(),
            Error::ForLoopPatternNotMatched(error) => error.short_message().to_string(),
            Error::CannotReduce(error) => error.short_message().to_string(),
            Error::InvalidReduceFunction(error) => error.short_message().to_string(),
            Error::InvalidForIterator(error) => error.short_message().to_string(),
            Error::NotAFunction(error) => error.short_message().to_string(),
            Error::SelfContradictoryPattern(error) => error.short_message().to_string(),
            _ => self.to_string(),
        }
    }

    pub fn primary_label(&self) -> Option<String> {
        match self {
            Error::MatchNotCovered(error) => {
                let uncovered = if error.uncovered_types.is_empty() {
                    error.checked_type.to_string()
                } else {
                    join(error.uncovered_types.iter(), ", ")
                };
                Some(format!("missing coverage for {uncovered}"))
            }
            Error::SetElseDoesNotDiverge(error) => Some(format!(
                "else branch returns {} instead of diverging",
                error.return_type
            )),
            Error::InvalidReduceFunction(error) => Some(format!(
                "reducer has type {}; expected a function compatible with {}",
                error.given_type, error.expected_type
            )),
            Error::ForLoopPatternNotMatched(_) => {
                Some("pattern cannot match iterator elements".to_string())
            }
            Error::InvalidForIterator(error) => {
                Some(format!("expected an iterator, found {}", error.given_type))
            }
            Error::InvalidStringEscape(error) => Some(invalid_string_escape_label(error)),
            Error::ImportIoError(error) => Some(format!("cannot read file: {}", error.source)),
            Error::ReturnOutsideFunction => {
                Some("`return` can only be used inside a function body".to_string())
            }
            Error::ContinueOutsideLoop => Some("`continue` must be inside a loop".to_string()),
            Error::BreakOutsideLoop => Some("`break` must be inside a loop".to_string()),
            Error::IntegerOverflow(_) => Some("cannot be represented as an int".to_string()),
            Error::Parsing(error) => Some(error.message().into_owned()),
            Error::CannotBeParsed(error) => Some(format!(
                "`{}` cannot be parsed as a variable value",
                error.input
            )),
            Error::VariableDoesntExist(error) => {
                Some(format!("variable `{}` is not defined", error.ident))
            }
            Error::WrongReturn(error) => Some(format!(
                "returned {} but function expects {}",
                error.returned, error.function_return_type
            )),
            Error::MissingReturn(error) => Some(format!(
                "function may exit without returning {}",
                error.return_type
            )),
            Error::InvalidBinaryOperation(error) => Some(format!(
                "cannot apply `{}` to {} and {}",
                error.op, error.lhs, error.rhs
            )),
            Error::InvalidTypeFilter(error) => Some(format!(
                "cannot apply type filter `?{}` to {}; expected an iterator",
                error.filter_type, error.iterator_type
            )),
            Error::InvalidMutInitialization(error) => Some(format!(
                "initialized with {} ({}) but declared as {}",
                error.given, error.given_type, error.declared
            )),
            Error::InvalidArrayLength(error) => Some(format!(
                "array length `{}` has type {}, expected int",
                error.ins, error.given_type
            )),
            Error::InvalidUnaryOperation(error) => Some(format!(
                "cannot apply operator `{}` to `{}` ({})",
                error.op, error.ins, error.given,
            )),
            Error::UnknownFunctionParameters(error) => Some(format!(
                "parameters of function `{}` cannot be determined from type {}",
                error.ident, error.function_type
            )),
            Error::InvalidTupleIndex(error) => {
                Some(format!("tuple index {} is out of bounds", error.index))
            }
            Error::InvalidCondition(error) => Some(format!(
                "condition `{}` has type {}; expected bool",
                error.ins, error.var_type
            )),
            Error::MissingStructField(error) => Some(format!(
                "struct field `{}` does not exist on '{}'",
                error.field_ident, error.struct_ident
            )),
            Error::InvalidIndexOperand(error) => Some(format!(
                "cannot index into `{}` ({})",
                error.ins, error.var_type
            )),
            Error::InvalidIndexType(error) => Some(format!(
                "index `{}` has type {}; expected int",
                error.ins, error.given_type
            )),
            Error::CannotTupleAccess(error) => Some(format!(
                "cannot access a tuple element of `{}` because it has type {}",
                error.ins, error.var_type
            )),
            Error::InvalidFieldAccess(error) => Some(format!(
                "`{}` has type {}, not a struct",
                error.ins, error.var_type
            )),
            Error::CannotSlice(error) => Some(format!(
                "cannot slice `{}` because it has type {}",
                error.ins, error.var_type
            )),
            Error::WrongNumberOfArguments(error) => Some(format!(
                "{} argument{} given",
                error.given_arguments,
                if error.expected_arguments == 1 {
                    ""
                } else {
                    "s"
                },
            )),
            Error::WrongArgument(error) => Some(format!("argument has type {}", error.given_type)),
            Error::SetPatternNotMatched(error) => Some(format!(
                "value `{}` has type {} and cannot match this pattern",
                error.ins, error.var_type
            )),
            Error::ArrayPatternRequiresElse(_) => {
                Some("array destructuring can fail when the value has too few elements".to_string())
            }
            Error::CannotReduce(error) => Some(format!(
                "cannot reduce `{}` because it has type {}",
                error.str, error.var_type
            )),
            Error::NotAFunction(error) => Some(format!(
                "`{}` has type {}, which is not a function",
                error.ins, error.value_type
            )),
            Error::SelfContradictoryPattern(_) => {
                Some("this pattern is self-contradictory".to_string())
            }
            _ => None,
        }
    }

    pub fn labels(&self, range: Range<usize>) -> Vec<Label<()>> {
        let primary_range = match self {
            Error::SetPatternNotMatched(error) => error.value_range.clone().unwrap_or(range),
            _ => range,
        };
        let primary = match self.primary_label() {
            Some(message) => Label::primary((), primary_range.clone()).with_message(message),
            None => Label::primary((), primary_range),
        };
        let mut labels = vec![primary];

        match self {
            Error::WrongReturn(error) => {
                if let Some(return_type_range) = error.function_return_type_range.clone() {
                    labels.push(
                        Label::secondary((), return_type_range).with_message(format!(
                            "function return type declared as {} here",
                            error.function_return_type
                        )),
                    );
                }
            }
            Error::MissingReturn(error) => {
                labels.push(
                    Label::secondary((), error.return_type_range.clone()).with_message(format!(
                        "return type declared as {} here",
                        error.return_type
                    )),
                );
            }
            Error::InvalidMutInitialization(error) => {
                labels.push(
                    Label::secondary((), error.declared_range.clone())
                        .with_message(format!("mutable type declared as {} here", error.declared)),
                );
            }
            Error::InvalidTypeFilter(error) => {
                labels.push(
                    Label::secondary((), error.filter_type_range.clone()).with_message(format!(
                        "type `{}` is used as the type filter",
                        error.filter_type
                    )),
                );
            }
            Error::InvalidIndexType(error) => {
                if let Some(operand_range) = error.operand_range.clone() {
                    labels.push(
                        Label::secondary((), operand_range)
                            .with_message("index expression used with this value".to_string()),
                    );
                }
            }
            Error::InvalidTupleIndex(error) => {
                labels.push(
                    Label::secondary((), error.tuple_range.clone()).with_message(format!(
                        "tuple `{}` has type {} and length {}",
                        error.ins, error.tuple_type, error.len
                    )),
                );
            }
            Error::MissingStructField(error) => {
                labels.push(
                    Label::secondary((), error.struct_range.clone()).with_message(format!(
                        "`{}` has type {}",
                        error.struct_ident, error.struct_type
                    )),
                );
            }
            Error::WrongNumberOfArguments(error) => {
                if let Some(function_range) = error.function_range.clone() {
                    labels.push(Label::secondary((), function_range).with_message(format!(
                        "function expects {} argument{}",
                        error.expected_arguments,
                        if error.expected_arguments == 1 {
                            ""
                        } else {
                            "s"
                        },
                    )));
                }
            }
            Error::WrongArgument(error) => {
                if let Some(function_range) = error.function_range.clone() {
                    labels.push(Label::secondary((), function_range).with_message(format!(
                        "parameter `{}` expects {}",
                        error.param.name, error.param.var_type
                    )));
                }
            }
            Error::SetPatternNotMatched(error) => {
                if let Some(pattern_range) = error.pattern_range.clone() {
                    labels.push(
                        Label::secondary((), pattern_range)
                            .with_message("pattern does not match this value".to_string()),
                    );
                }
            }
            Error::ArrayPatternRequiresElse(error) => {
                labels.push(
                    Label::secondary((), error.value_range.clone())
                        .with_message("this is the value being destructured".to_string()),
                );
            }
            Error::ForLoopPatternNotMatched(error) => {
                labels.push(
                    Label::secondary((), error.iterator_range.clone()).with_message(format!(
                        "iterator yields values of type {}",
                        error.element_type
                    )),
                );
            }
            Error::SetElseDoesNotDiverge(_) => {}
            _ => {}
        }

        labels
    }

    pub fn notes(&self) -> Vec<String> {
        match self {
            Error::MatchNotCovered(error) => {
                let uncovered = if error.uncovered_types.is_empty() {
                    error.checked_type.to_string()
                } else {
                    join(error.uncovered_types.iter(), ", ")
                };
                vec![
                    format!("Uncovered types: {uncovered}"),
                    "Possible fix: add an else (`=>`) arm or add patterns covering the listed types"
                        .to_string(),
                ]
            }
            Error::InvalidStringEscape(_) => vec![
                "String literals must use valid escape sequences".to_string(),
                "Possible fix: correct the escape or use `\\\\`, `\\\"`, `\\n`, `\\t`, `\\xNN`, or a valid Unicode escape such as `\\u{1F600}`"
                    .to_string(),
            ],
            Error::ImportIoError(error) => {
                let fix = match error.source.kind() {
                    std::io::ErrorKind::NotFound => {
                        "Possible fix: check the path spelling and confirm the file exists relative to the process working directory"
                    }
                    std::io::ErrorKind::PermissionDenied => {
                        "Possible fix: grant read permission for the file and search permission for its parent directories"
                    }
                    std::io::ErrorKind::InvalidData => {
                        "Possible fix: save the imported source as valid UTF-8 text"
                    }
                    _ => {
                        "Possible fix: check that the path names a readable file and that the filesystem is available"
                    }
                };
                vec![
                    fix.to_string(),
                ]
            }
            Error::ReturnOutsideFunction => vec![
                "A return statement exits the currently executing function, so it has no target outside a function body"
                    .to_string(),
                "Possible fix: move the statement into a function, or use the expression directly if a value is needed here"
                    .to_string(),
            ],
            Error::ContinueOutsideLoop => vec![
                "A `continue` statement skips to the next iteration of the innermost enclosing loop, but no loop encloses this statement"
                    .to_string(),
                "Possible fix: move it inside a `loop`, `while`, or `for` body, or remove it if no iteration should be skipped"
                    .to_string(),
            ],
            Error::BreakOutsideLoop => vec![
                "A `break` statement exits the innermost enclosing loop, but no loop encloses this statement"
                    .to_string(),
                "Possible fix: move it inside a `loop`, `while`, or `for` body, or remove it if no loop should be exited"
                    .to_string(),
            ],
            Error::IntegerOverflow(_) => vec![
                format!(
                    "The `int` type supports values from {} to {}",
                    i64::MIN,
                    i64::MAX
                ),
                "Possible fix: use a value within this range, or split the calculation into smaller steps"
                    .to_string(),
            ],
            Error::CannotBeParsed(_) => vec![
                "The input could not be converted to one of the supported variable values"
                    .to_string(),
                "Possible fix: check the value's format and ensure it is representable by its target type"
                    .to_string(),
            ],
            Error::VariableDoesntExist(_) => vec![
                "A variable must be declared in the current scope or an enclosing scope before it can be used"
                    .to_string(),
                "Possible fix: check the variable name for a typo or declare it before this use"
                    .to_string(),
            ],
            Error::WrongReturn(error) => vec![
                format!(
                    "The return expression has type {}, but the function was declared to return {}",
                    error.returned, error.function_return_type
                ),
                "Possible fix: return a value matching the declared return type or update the return type declaration"
                    .to_string(),
            ],
            Error::MissingReturn(_) => vec![
                "This function must return a value on every execution path".to_string(),
                "Possible fix: add a `return` statement at the end of the function or change the return type to include `#None`"
                    .to_string(),
            ],
            Error::InvalidTypeFilter(_) => vec![
                format!("An iterator is a function matching type `{}`", *ITERATOR_TYPE),
                "Possible fix: apply `?T` to an iterator, or remove the type filter"
                    .to_string(),
            ],
            Error::InvalidBinaryOperation(error) => vec![
                format!(
                    "Operator `{}` cannot be applied to left operand type {} and right operand type {}",
                    error.op, error.lhs, error.rhs
                ),
                "Possible fix: convert operands to compatible types or use an operation supported by both types"
                    .to_string(),
            ],
            Error::InvalidMutInitialization(error) => vec![
                format!(
                    "The mutable value was declared as {}, but the initializer has type {}",
                    error.declared, error.given_type
                ),
                "Possible fix: change the initializer to match the declared type or update the `mut` type declaration"
                    .to_string(),
            ],
            Error::InvalidArrayLength(error) => vec![
                format!(
                    "Array repeat length expressions must have type int, but `{}` has type {}",
                    error.ins, error.given_type
                ),
                "Possible fix: change the length expression to produce an int value"
                    .to_string(),
            ],
            Error::InvalidUnaryOperation(error) => vec![
                format!(
                    "Operator `{}` requires {}",
                    error.op, error.expected
                ),
                "Possible fix: change the operand type or use a unary operator that supports this type"
                    .to_string(),
            ],
            Error::UnknownFunctionParameters(error) => vec![
                format!(
                    "The type of function `{}` is {}, and its overload parameter types cannot be combined unambiguously",
                    error.ident, error.function_type
                ),
                "Possible fix: use an explicit function type or split the call into unambiguous branches".to_string(),
            ],
            Error::InvalidTupleIndex(error) => vec![
                format!(
                    "Tuple `{}` has type {} and valid indices from 0 to {}, but index {} was used",
                    error.ins,
                    error.tuple_type,
                    error.len.saturating_sub(1),
                    error.index
                ),
                "Possible fix: use an index within the tuple length or change the tuple value"
                    .to_string(),
            ],
            Error::MissingStructField(_) => vec![
                "Possible fix: use an existing field name"
                    .to_string(),
            ],
            Error::InvalidIndexType(error) => vec![
                format!(
                    "Index expression `{}` has type {}, but indexing requires an int",
                    error.ins, error.given_type
                ),
                "Possible fix: change the index expression to produce int".to_string(),
            ],
            Error::InvalidIndexOperand(_) => vec![
                "Indexing requires a string or array value".to_string(),
            ],
            Error::CannotTupleAccess(error) => {
                let mut notes =
                    vec!["Tuple element access requires a tuple value".to_string()];
                match &error.var_type {
                    Type::Array(_) | Type::String => notes.push(
                        "Possible fix: use indexing (`value[index]`) to access an element"
                            .to_string(),
                    ),
                    _ => {}
                }
                notes
            }
            Error::InvalidFieldAccess(_) => vec![
                "Field access with `.` is only supported for struct values".to_string(),
                "Possible fix: use a struct value with the desired field"
                    .to_string(),
            ],
            Error::CannotSlice(_) => vec![
                "Slicing is supported for values of type string or array".to_string(),
                "Possible fix: convert the value to a string or array before slicing".to_string(),
            ],
            Error::WrongNumberOfArguments(error) => {
                let fix = if error.expected_arguments > error.given_arguments {
                    format!(
                        "Possible fix: provide the missing argument{} so the call has exactly {}",
                        if error.expected_arguments - error.given_arguments == 1 {
                            ""
                        } else {
                            "s"
                        },
                        error.expected_arguments
                    )
                } else {
                    format!(
                        "Possible fix: remove the extra argument{} so the call has exactly {}",
                        if error.given_arguments - error.expected_arguments == 1 {
                            ""
                        } else {
                            "s"
                        },
                        error.expected_arguments
                    )
                };
                vec![
                    fix,
                ]
            }
            Error::WrongArgument(error) => vec![
                format!(
                    "Possible fix: provide an argument of type {} or change the parameter type",
                    error.param.var_type
                ),
            ],
            Error::SetPatternNotMatched(error) => vec![
                format!(
                    "The pattern `{}` cannot match a value of type {}",
                    error.pattern, error.var_type
                ),
                "Possible fix: change the pattern or type annotation to match the value, or add an `else` branch if destructuring can fail"
                    .to_string(),
            ],
            Error::ForLoopPatternNotMatched(error) => {
                let mut notes = vec![
                    "Possible fix: change the pattern to match each value yielded by the iterator"
                        .to_string(),
                ];
                if let Some(filter_type) = &error.filter_type {
                    notes.push(format!(
                        "If you intended to skip other values, filter the iterator first with `iterator ? {filter_type}`"
                    ));
                }
                notes
            }
            Error::ArrayPatternRequiresElse(_) => vec![
                "Array destructuring may fail when the value has fewer elements than the pattern expects"
                    .to_string(),
                "Possible fix: add an `else` branch to handle values that do not match the array pattern"
                    .to_string(),
            ],
            Error::SetElseDoesNotDiverge(_) => vec![
                "A `set ... else` branch must not continue normally because it runs only when the pattern fails"
                    .to_string(),
                "Possible fix: end the branch with `return`, `break`, or `continue`, or another diverging expression"
                    .to_string(),
            ],
            Error::InvalidForIterator(error) => {
                let mut notes = vec![format!(
                    "An iterator is a zero-argument function of type `{}` that returns `#Some(value)` for each item, then `#None` when exhausted",
                    *ITERATOR_TYPE
                )];
                if matches!(&error.given_type, Type::Array(_)) {
                    notes.push(
                        "Possible fix: append `~` to convert this array to an iterator"
                            .to_string(),
                    );
                } else {
                    notes.push("Possible fix: provide an iterator expression".to_string());
                }
                notes
            }
            Error::CannotReduce(error) => vec![
                format!(
                    "The `$` reduction operator requires an iterator, but `{}` has type {}",
                    error.str, error.var_type
                ),
                "Possible fix: provide an iterator expression that yields values with the `#Some(value)` and `#None` protocol"
                    .to_string(),
            ],
            Error::InvalidReduceFunction(_) => vec![
                "A reducer must be a function that accepts the accumulator and each iterator element, then returns a value"
                    .to_string(),
                "Possible fix: provide a reducer function with parameters compatible with the accumulator and iterator element types"
                    .to_string(),
            ],
            Error::NotAFunction(error) => vec![
                format!(
                    "Only values with a function type can be called; `{}` has type {}",
                    error.ins, error.value_type
                ),
            ],
            Error::InvalidCondition(error) => vec![
                format!(
                    "Condition `{}` has type {}, but control-flow conditions must have type bool",
                    error.ins, error.var_type
                ),
                "Possible fix: replace it with a boolean expression or compare its value to produce bool"
                    .to_string(),
            ],
            _ => vec![],
        }
    }

    pub fn diagnostic(&self, range: Range<usize>) -> Diagnostic<()> {
        let mut diagnostic = Diagnostic::error()
            .with_message(self.short_message())
            .with_labels(self.labels(range));

        let notes = self.notes();
        if !notes.is_empty() {
            diagnostic = diagnostic.with_notes(notes);
        }

        diagnostic
    }
}
