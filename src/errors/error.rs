use crate::{
    BinOperator, Source,
    function::Param,
    unary_operator::UnaryOperator,
    variable::{Type, r#type::ITERATOR_TYPE},
};
use codespan_reporting::{
    diagnostic::{Diagnostic, Label},
    files::{Error as FilesError, SimpleFile},
    term::{
        self,
        termcolor::{ColorChoice, StandardStream},
    },
};
use derive_more::{Display, From};
use itertools::join;
use match_any::match_any;
use pest::error::InputLocation;
use simplesl_parser::Rule;
use std::{
    fmt::{self},
    ops::Range,
    sync::Arc,
};

#[derive(Debug, Display, PartialEq)]
#[display("Errors in {} {{\n{}\n}}", source.name().unwrap_or("code"), join(errors, "\n"))]
pub struct ErrorsWithSource {
    pub source: Source,
    pub errors: Vec<ErrorWithRange>,
}

impl std::error::Error for ErrorsWithSource {}

impl ErrorsWithSource {
    pub fn report(&self) -> Result<(), FilesError> {
        let file = SimpleFile::new(
            self.source.name().unwrap_or("default"),
            self.source.content(),
        );
        for error in self.errors.iter() {
            error.report(&file)?;
        }
        Ok(())
    }
}

#[derive(Debug, Display, PartialEq)]
#[display("{error} on {}:{}", range.start, range.end)]
pub struct ErrorWithRange {
    pub error: Error,
    pub range: Range<usize>,
}

impl ErrorWithRange {
    fn report(&self, file: &SimpleFile<&str, &str>) -> Result<(), FilesError> {
        if let Error::ErrorsWithSource(error) = &self.error {
            return error.report();
        }

        let diagnostic = self.error.diagnostic(self.range.clone());

        let writer = StandardStream::stderr(ColorChoice::Auto);
        let config = codespan_reporting::term::Config::default();

        term::emit_to_write_style(&mut writer.lock(), &config, file, &diagnostic)
    }
}

impl std::error::Error for ErrorWithRange {}

impl From<pest::error::Error<Rule>> for ErrorWithRange {
    fn from(value: pest::error::Error<Rule>) -> Self {
        let range = range_from_input_location(value.location);
        let error = value.variant.into();
        Self { error, range }
    }
}

pub(crate) fn range_from_input_location(loc: InputLocation) -> Range<usize> {
    match loc {
        InputLocation::Pos(start) => start..start,
        InputLocation::Span((start, end)) => start..end,
    }
}

#[derive(Debug, From, Display)]
pub enum Error {
    #[display("Break outside loop")]
    BreakOutsideLoop,
    #[from]
    UnknownFunctionParameters(UnknownFunctionParameters),
    #[from]
    CannotReduce(CannotReduce),
    #[from]
    InvalidReduceFunction(InvalidReduceFunction),
    #[from]
    InvalidForIterator(InvalidForIterator),
    #[display("Continue outside loop")]
    ContinueOutsideLoop,
    #[from]
    VariableDoesntExist(VariableDoesntExist),
    #[from]
    WrongNumberOfArguments(WrongNumberOfArguments),
    #[from]
    InvalidTupleIndex(InvalidTupleIndex),
    #[from]
    CannotBeParsed(CannotBeParsed),
    #[from]
    InvalidIndexOperand(InvalidIndexOperand),
    #[from]
    CannotTupleAccess(CannotTupleAccess),
    #[from]
    InvalidFieldAccess(InvalidFieldAccess),
    #[from]
    InvalidIndexType(InvalidIndexType),
    #[from]
    CannotSlice(CannotSlice),
    #[from]
    MatchNotCovered(MatchNotCovered),
    #[from]
    #[display("{_0}")]
    ImportIoError(ImportIoError),
    #[from]
    Parsing(pest::error::ErrorVariant<Rule>),
    #[from]
    IntegerOverflow(IntegerOverflow),
    #[from]
    InvalidUnaryOperation(InvalidUnaryOperation),
    #[from]
    InvalidStringEscape(unescaper::Error),
    #[from]
    InvalidBinaryOperation(InvalidBinaryOperation),
    #[from]
    InvalidTypeFilter(InvalidTypeFilter),
    #[from]
    WrongReturn(WrongReturn),
    #[display("Return statement can only be used inside of function body")]
    ReturnOutsideFunction,
    #[from]
    MissingReturn(MissingReturn),
    #[from]
    MissingStructField(MissingStructField),
    #[from]
    SelfContradictoryPattern(SelfContradictoryPattern),
    #[from]
    ArrayPatternRequiresElse(ArrayPatternRequiresElse),
    #[from]
    SetElseDoesNotDiverge(SetElseDoesNotDiverge),
    #[from]
    ForLoopPatternNotMatched(ForLoopPatternNotMatched),
    #[from]
    SetPatternNotMatched(SetPatternNotMatched),
    #[from]
    InvalidArrayLength(InvalidArrayLength),
    #[from]
    NotAFunction(NotAFunction),
    #[from]
    WrongArgument(WrongArgument),
    #[from]
    InvalidCondition(InvalidCondition),
    #[from]
    InvalidMutInitialization(InvalidMutInitialization),
    #[from]
    ErrorsWithSource(ErrorsWithSource),
}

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
                "Possible fix: use a struct value with the desired field, or use indexing if this is an array or tuple"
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

fn invalid_string_escape_label(error: &unescaper::Error) -> String {
    match error {
        unescaper::Error::IncompleteStr(_) => "incomplete escape sequence".to_string(),
        unescaper::Error::InvalidChar { .. } => "invalid escape sequence".to_string(),
        unescaper::Error::ParseIntError { .. } => "invalid numeric escape sequence".to_string(),
    }
}

impl PartialEq for Error {
    fn eq(&self, other: &Self) -> bool {
        match_any! { (self, other),
            (Self::VariableDoesntExist(l0), Self::VariableDoesntExist(r0))
            | (Self::CannotBeParsed(l0), Self::CannotBeParsed(r0))
            | (Self::InvalidIndexOperand(l0), Self::InvalidIndexOperand(r0))
            | (Self::InvalidIndexType(l0), Self::InvalidIndexType(r0))
            | (Self::Parsing(l0), Self::Parsing(r0))
            | (Self::IntegerOverflow(l0), Self::IntegerOverflow(r0))
            | (Self::NotAFunction(l0), Self::NotAFunction(r0))
            | (Self::UnknownFunctionParameters(l0), Self::UnknownFunctionParameters(r0))
            | (Self::CannotReduce(l0), Self::CannotReduce(r0))
            | (Self::InvalidReduceFunction(l0), Self::InvalidReduceFunction(r0))
            | (Self::InvalidForIterator(l0), Self::InvalidForIterator(r0))
            | (Self::SelfContradictoryPattern(l0), Self::SelfContradictoryPattern(r0))
            | (Self::WrongNumberOfArguments(l0), Self::WrongNumberOfArguments(r0))
            | (Self::InvalidTupleIndex(l0), Self::InvalidTupleIndex(r0))
            | (Self::InvalidUnaryOperation(l0), Self::InvalidUnaryOperation(r0))
            | (Self::InvalidBinaryOperation(l0), Self::InvalidBinaryOperation(r0))
            | (Self::InvalidTypeFilter(l0), Self::InvalidTypeFilter(r0))
            | (Self::WrongReturn(l0), Self::WrongReturn(r0))
            | (Self::MissingReturn(l0), Self::MissingReturn(r0))
            | (Self::MissingStructField(l0), Self::MissingStructField(r0))
            | (Self::SetPatternNotMatched(l0), Self::SetPatternNotMatched(r0))
            | (Self::SetElseDoesNotDiverge(l0), Self::SetElseDoesNotDiverge(r0))
            | (Self::ForLoopPatternNotMatched(l0), Self::ForLoopPatternNotMatched(r0))
            | (Self::WrongArgument(l0), Self::WrongArgument(r0))
            | (Self::InvalidMutInitialization(l0), Self::InvalidMutInitialization(r0))
            | (Self::InvalidCondition(l0), Self::InvalidCondition(r0))
            | (Self::CannotTupleAccess(l0), Self::CannotTupleAccess(r0))
            | (Self::InvalidFieldAccess(l0), Self::InvalidFieldAccess(r0))
            | (Self::CannotSlice(l0), Self::CannotSlice(r0))
            | (Self::MatchNotCovered(l0), Self::MatchNotCovered(r0))
            | (Self::ErrorsWithSource(l0), Self::ErrorsWithSource(r0))
                => l0 == r0,
            (Self::ImportIoError(l0), Self::ImportIoError(r0))
            | (Self::InvalidStringEscape(l0), Self::InvalidStringEscape(r0)) => {
                l0.to_string() == r0.to_string()
            },
            _ => core::mem::discriminant(self) == core::mem::discriminant(other)
        }
    }
}

impl std::error::Error for Error {}

#[derive(Debug, Display)]
#[display("Failed to import `{path}`: {source}")]
pub struct ImportIoError {
    pub path: Box<str>,
    pub source: std::io::Error,
}

impl PartialEq for ImportIoError {
    fn eq(&self, other: &Self) -> bool {
        self.path == other.path && self.source.to_string() == other.source.to_string()
    }
}

impl Eq for ImportIoError {}

impl std::error::Error for ImportIoError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct MatchNotCovered {
    pub checked_type: Type,
    pub uncovered_types: Vec<Type>,
}

impl fmt::Display for MatchNotCovered {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Match must cover all possible values. ")
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display("Cannot determine parameter types for function {ident} with type {function_type}")]
pub struct UnknownFunctionParameters {
    pub ident: Arc<str>,
    pub function_type: Type,
}

impl UnknownFunctionParameters {
    pub fn short_message(&self) -> &'static str {
        "Unknown function parameters"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display("Cannot reduce {str} of type {var_type}. An iterator is required")]
pub struct CannotReduce {
    pub str: Arc<str>,
    pub var_type: Type,
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display("Invalid reducer type {given_type}; expected a function compatible with {expected_type}")]
pub struct InvalidReduceFunction {
    pub given_type: Type,
    pub expected_type: Type,
}

impl InvalidReduceFunction {
    pub fn short_message(&self) -> &'static str {
        "Invalid reduction function"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display("Cannot iterate over {expression} of type {given_type}; an iterator is required")]
pub struct InvalidForIterator {
    pub expression: Arc<str>,
    pub given_type: Type,
}

impl InvalidForIterator {
    pub fn short_message(&self) -> &'static str {
        "Invalid for-loop iterator"
    }
}

impl CannotReduce {
    pub fn short_message(&self) -> &'static str {
        "Cannot reduce this value"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display(
    "Variable `{ident}` does not exist. Check that it is spelled correctly and declared in this scope"
)]
pub struct VariableDoesntExist {
    pub ident: Arc<str>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct WrongNumberOfArguments {
    pub function: Arc<str>,
    pub expected_arguments: usize,
    pub given_arguments: usize,
    pub function_range: Option<Range<usize>>,
}

impl fmt::Display for WrongNumberOfArguments {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} expected {} argument{}, but received {}",
            self.function,
            self.expected_arguments,
            if self.expected_arguments == 1 {
                ""
            } else {
                "s"
            },
            self.given_arguments
        )
    }
}

impl WrongNumberOfArguments {
    pub fn short_message(&self) -> &'static str {
        "Wrong number of arguments"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display(
    "Cannot access tuple element {index} on `{ins}`: tuple type {tuple_type} has length {len}"
)]
pub struct InvalidTupleIndex {
    pub index: usize,
    pub ins: Arc<str>,
    pub len: usize,
    pub tuple_type: Type,
    pub index_range: Range<usize>,
    pub tuple_range: Range<usize>,
}

impl InvalidTupleIndex {
    pub fn short_message(&self) -> &'static str {
        "Tuple index out of bounds"
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct InvalidUnaryOperation {
    pub ins: Arc<str>,
    pub op: UnaryOperator,
    pub expected: Type,
    pub given: Type,
}

impl InvalidUnaryOperation {
    pub fn short_message(&self) -> &'static str {
        "Invalid unary operation"
    }
}

impl fmt::Display for InvalidUnaryOperation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.op.is_prefix() {
            write!(
                f,
                "Cannot apply prefix operator {} to {}: expected an operand of type {}, but got {}",
                self.op, self.ins, self.expected, self.given
            )
        } else {
            write!(
                f,
                "Cannot apply postfix operator {} to {}: expected an operand of type {}, but got {}",
                self.op, self.ins, self.expected, self.given
            )
        }
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display("Cannot apply operator {op} to operands of types {lhs} and {rhs}")]
pub struct InvalidBinaryOperation {
    pub lhs: Type,
    pub op: BinOperator,
    pub rhs: Type,
}

impl InvalidBinaryOperation {
    pub fn short_message(&self) -> &'static str {
        "Invalid binary operation"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display("Cannot apply type filter `?{filter_type}` to non-iterator type {iterator_type}")]
pub struct InvalidTypeFilter {
    pub iterator_type: Type,
    pub filter_type: Type,
    pub filter_type_range: Range<usize>,
}

impl InvalidTypeFilter {
    pub fn short_message(&self) -> &'static str {
        "Invalid type filter"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display(
                    "Cannot return {returned} from function{}\n\
                    Function{0} declared to return {function_return_type}",
                    function_name
                        .as_deref()
                        .map(|value| format!(" {value}"))
                        .unwrap_or("".into()))]
pub struct WrongReturn {
    pub function_name: Option<Arc<str>>,
    pub function_return_type: Type,
    pub returned: Type,
    pub function_return_type_range: Option<Range<usize>>,
}

impl WrongReturn {
    pub fn short_message(&self) -> &'static str {
        "Wrong return type"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display("Function{} declared to return {return_type} may exit without returning any value\n\
                add return statement at the end of the function or change return type of the function to include #None",
                function_name
                    .as_deref()
                    .map(|value| format!(" {value}"))
                    .unwrap_or("".into()))]
pub struct MissingReturn {
    pub function_name: Option<Arc<str>>,
    pub return_type: Type,
    pub return_type_range: Range<usize>,
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display("Struct `{struct_ident}` of type {struct_type} has no field `{field_ident}`")]
pub struct MissingStructField {
    pub struct_ident: Arc<str>,
    pub field_ident: Arc<str>,
    pub struct_type: Type,
    pub struct_range: Range<usize>,
    pub field_range: Range<usize>,
}

impl MissingStructField {
    pub fn short_message(&self) -> &'static str {
        "Missing struct field"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display("{ins} of type {var_type} doesn't match pattern {pattern}")]
pub struct SetPatternNotMatched {
    pub ins: Arc<str>,
    pub var_type: Type,
    pub pattern: Arc<str>,
    pub value_range: Option<Range<usize>>,
    pub pattern_range: Option<Range<usize>>,
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display("Array destructuring requires an else branch to handle values that do not match")]
pub struct ArrayPatternRequiresElse {
    pub value_range: Range<usize>,
}

impl ArrayPatternRequiresElse {
    pub fn short_message(&self) -> &'static str {
        "Array pattern requires else branch"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display("Set else branch must diverge, but returns {return_type}")]
pub struct SetElseDoesNotDiverge {
    pub return_type: Type,
}

impl SetElseDoesNotDiverge {
    pub fn short_message(&self) -> &'static str {
        "Set else branch does not diverge"
    }
}

impl SetPatternNotMatched {
    pub fn short_message(&self) -> &'static str {
        "Pattern does not match value"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display("For-loop pattern {pattern} cannot match iterator elements of type {element_type}")]
pub struct ForLoopPatternNotMatched {
    pub pattern: Arc<str>,
    pub element_type: Type,
    pub iterator_range: Range<usize>,
    pub filter_type: Option<Type>,
}

impl ForLoopPatternNotMatched {
    pub fn short_message(&self) -> &'static str {
        "For-loop pattern cannot match iterator elements"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display(
                    "Argument {} of function {function} must be {}, but {given} has type {given_type}",
                    param.name, param.var_type)]
pub struct WrongArgument {
    pub function: Arc<str>,
    pub param: Param,
    pub given: Arc<str>,
    pub given_type: Type,
    pub function_range: Option<Range<usize>>,
}

impl WrongArgument {
    pub fn short_message(&self) -> &'static str {
        "Wrong argument type"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display(
    "Mutable value declared as {declared} is initialized with {given} of incompatible type {given_type}"
)]
pub struct InvalidMutInitialization {
    pub declared: Type,
    pub given: Arc<str>,
    pub given_type: Type,
    pub declared_range: Range<usize>,
}

impl InvalidMutInitialization {
    pub fn short_message(&self) -> &'static str {
        "Invalid mutable initialization"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display("Condition `{ins}` has type {var_type}; control-flow conditions must be bool")]
pub struct InvalidCondition {
    pub ins: Arc<str>,
    pub var_type: Type,
}

impl InvalidCondition {
    pub fn short_message(&self) -> &'static str {
        "Invalid condition type"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display(
    "Cannot access element of {ins} which is {var_type}. Only accessing elements of tuple is possible"
)]
pub struct CannotTupleAccess {
    pub ins: Arc<str>,
    pub var_type: Type,
}

impl CannotTupleAccess {
    pub fn short_message(&self) -> &'static str {
        "Cannot access tuple element"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display(
    "Cannot access a field of `{ins}` because it has type {var_type}; field access requires a struct"
)]
pub struct InvalidFieldAccess {
    pub ins: Arc<str>,
    pub var_type: Type,
}

impl InvalidFieldAccess {
    pub fn short_message(&self) -> &'static str {
        "Invalid field access"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display(
    "Cannot slice {ins} which is {var_type}. Only variables of type string | [any] can be sliced"
)]
pub struct CannotSlice {
    pub ins: Arc<str>,
    pub var_type: Type,
}

impl CannotSlice {
    pub fn short_message(&self) -> &'static str {
        "Cannot slice this value"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display(
    "Cannot parse `{input}` as a variable value; check its format and whether it is representable"
)]
pub struct CannotBeParsed {
    pub input: Box<str>,
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display("Cannot index into `{ins}` of type {var_type}; indexing requires string or array")]
pub struct InvalidIndexOperand {
    pub ins: Arc<str>,
    pub var_type: Type,
}

impl InvalidIndexOperand {
    pub fn short_message(&self) -> &'static str {
        "Invalid indexing operand"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display("Index `{ins}` has type {given_type}; indexing requires int")]
pub struct InvalidIndexType {
    pub ins: Arc<str>,
    pub given_type: Type,
    pub index_range: Range<usize>,
    pub operand_range: Option<Range<usize>>,
}

impl InvalidIndexType {
    pub fn short_message(&self) -> &'static str {
        "Invalid index type"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display("Integer literal {literal} is too large to fit in an int")]
pub struct IntegerOverflow {
    pub literal: Box<str>,
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display("Cannot create array with length `{ins}` of type {given_type}; array length must be int")]
pub struct InvalidArrayLength {
    pub ins: Arc<str>,
    pub given_type: Type,
}

impl InvalidArrayLength {
    pub fn short_message(&self) -> &'static str {
        "Invalid array length"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display("Pattern {pattern} is self-contradictory")]
pub struct SelfContradictoryPattern {
    pub pattern: Arc<str>,
}

impl SelfContradictoryPattern {
    pub fn short_message(&self) -> &'static str {
        "Self-contradictory pattern"
    }
}

#[derive(Debug, PartialEq, Eq, Display)]
#[display("Cannot call `{ins}` of type {value_type}; a function value is required")]
pub struct NotAFunction {
    pub ins: Arc<str>,
    pub value_type: Type,
}

impl NotAFunction {
    pub fn short_message(&self) -> &'static str {
        "Value is not a function"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate as simplesl;
    use simplesl_macros::var_type;

    #[test]
    fn invalid_field_access_has_diagnostic_details() {
        let error = InvalidFieldAccess {
            ins: "count".into(),
            var_type: Type::Int,
        };

        assert!(error.to_string().contains("field access requires a struct"));

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Invalid field access");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("`count` has type int, not a struct")
        );
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(0..5);
        assert_eq!(diagnostic.message, "Invalid field access");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.labels[0].range, 0..5);
        assert_eq!(diagnostic.labels[0].message, error.primary_label().unwrap());
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn integer_overflow_has_diagnostic_details() {
        let error = IntegerOverflow {
            literal: "9223372036854775808".into(),
        };

        assert!(error.to_string().contains("too large to fit in an int"));

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Integer literal out of range");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("cannot be represented as an int")
        );
        assert_eq!(error.notes().len(), 2);
        assert!(error.notes()[0].contains(&i64::MIN.to_string()));
        assert!(error.notes()[0].contains(&i64::MAX.to_string()));

        let diagnostic = error.diagnostic(5..24);
        assert_eq!(diagnostic.message, "Integer literal out of range");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.labels[0].range, 5..24);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn break_outside_loop_has_diagnostic_details() {
        let error = Error::BreakOutsideLoop;

        assert_eq!(error.short_message(), "Break outside loop");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("`break` must be inside a loop")
        );
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(3..8);
        assert_eq!(diagnostic.message, "Break outside loop");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.labels[0].range, 3..8);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn continue_outside_loop_has_diagnostic_details() {
        let error = Error::ContinueOutsideLoop;

        assert_eq!(error.short_message(), "Continue outside loop");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("`continue` must be inside a loop")
        );
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(3..11);
        assert_eq!(diagnostic.message, "Continue outside loop");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.labels[0].range, 3..11);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn return_outside_function_has_diagnostic_details() {
        let error = Error::ReturnOutsideFunction;

        assert!(
            error
                .to_string()
                .contains("only be used inside of function body")
        );
        assert_eq!(error.short_message(), "Return outside function");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("`return` can only be used inside a function body")
        );
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(3..9);
        assert_eq!(diagnostic.message, "Return outside function");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.labels[0].range, 3..9);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn import_io_error_has_path_and_actionable_diagnostic() {
        let error = ImportIoError {
            path: "missing.sl".into(),
            source: std::io::Error::new(std::io::ErrorKind::NotFound, "file not found"),
        };

        assert_eq!(
            error.to_string(),
            "Failed to import `missing.sl`: file not found"
        );
        assert!(std::error::Error::source(&error).is_some());

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Cannot import file");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("cannot read file: file not found")
        );
        assert_eq!(error.notes().len(), 1);
        assert!(error.notes()[0].contains("file exists"));

        let diagnostic = error.diagnostic(4..18);
        assert_eq!(diagnostic.message, "Cannot import file");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.labels[0].range, 4..18);
        assert_eq!(
            diagnostic.labels[0].message,
            "cannot read file: file not found"
        );
        assert_eq!(diagnostic.notes.len(), 1);
    }

    #[test]
    fn cannot_be_parsed_has_diagnostic_details() {
        let error = CannotBeParsed {
            input: "1.2.3".into(),
        };

        assert!(
            error
                .to_string()
                .contains("check its format and whether it is representable")
        );

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Invalid value");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("`1.2.3` cannot be parsed as a variable value")
        );
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(2..7);
        assert_eq!(diagnostic.message, "Invalid value");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.labels[0].range, 2..7);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn cannot_unescape_string_has_diagnostic_details() {
        let error = unescaper::unescape("\\q").unwrap_err();

        let error = Error::InvalidStringEscape(error);
        assert_eq!(error.short_message(), "Invalid string escape");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("invalid escape sequence")
        );
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(0..4);
        assert_eq!(diagnostic.message, "Invalid string escape");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.labels[0].range, 0..4);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn invalid_string_escape_label_describes_failure() {
        let incomplete = Error::InvalidStringEscape(unescaper::unescape("\\x0").unwrap_err());
        let invalid_number = Error::InvalidStringEscape(unescaper::unescape("\\xGG").unwrap_err());

        assert_eq!(
            incomplete.primary_label().as_deref(),
            Some("incomplete escape sequence")
        );
        assert_eq!(
            invalid_number.primary_label().as_deref(),
            Some("invalid numeric escape sequence")
        );
    }

    #[test]
    fn parsing_error_has_diagnostic_details() {
        let variant = pest::error::ErrorVariant::ParsingError {
            positives: vec![Rule::expr],
            negatives: vec![],
        };
        let expected = variant.message().into_owned();
        let error = Error::from(variant);

        assert!(error.to_string().contains("parsing error"));
        assert_eq!(error.short_message(), "Syntax error");
        assert_eq!(error.primary_label().as_deref(), Some(expected.as_str()));
        assert_eq!(error.notes().len(), 0);

        let diagnostic = error.diagnostic(3..4);
        assert_eq!(diagnostic.message, "Syntax error");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.labels[0].range, 3..4);
        assert_eq!(diagnostic.notes.len(), 0);
    }

    #[test]
    fn variable_doesnt_exist_has_diagnostic_details() {
        let error = VariableDoesntExist {
            ident: "missing".into(),
        };

        assert!(
            error
                .to_string()
                .contains("Check that it is spelled correctly and declared in this scope")
        );

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Undefined variable");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("variable `missing` is not defined")
        );
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(4..11);
        assert_eq!(diagnostic.message, "Undefined variable");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.labels[0].range, 4..11);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn self_contradictory_pattern_has_diagnostic_details() {
        let error = SelfContradictoryPattern {
            pattern: "(a, b): any".into(),
        };

        assert!(error.to_string().contains("self-contradictory"));

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Self-contradictory pattern");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("this pattern is self-contradictory")
        );
        assert_eq!(error.notes().len(), 0);

        let diagnostic = error.diagnostic(0..12);
        assert_eq!(diagnostic.message, "Self-contradictory pattern");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.notes.len(), 0);
    }

    #[test]
    fn set_pattern_not_matched_has_diagnostic_details() {
        let error = SetPatternNotMatched {
            ins: "value".into(),
            var_type: Type::Int,
            pattern: "(left, right): (int, int)".into(),
            value_range: Some(20..25),
            pattern_range: Some(0..26),
        };

        assert!(error.to_string().contains("doesn't match pattern"));

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Pattern does not match value");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("value `value` has type int and cannot match this pattern")
        );
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(0..30);
        assert_eq!(diagnostic.message, "Pattern does not match value");
        assert_eq!(diagnostic.labels.len(), 2);
        assert_eq!(diagnostic.labels[0].range, 20..25);
        assert_eq!(diagnostic.labels[1].range, 0..26);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn array_pattern_requires_else_has_diagnostic_details() {
        let error = ArrayPatternRequiresElse {
            value_range: 18..25,
        };
        assert!(error.to_string().contains("requires an else branch"));

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Array pattern requires else branch");
        assert_eq!(
            error.primary_label(),
            Some("array destructuring can fail when the value has too few elements".to_string())
        );
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(0..12);
        assert_eq!(diagnostic.message, "Array pattern requires else branch");
        assert_eq!(diagnostic.labels.len(), 2);
        assert_eq!(diagnostic.labels[0].range, 0..12);
        assert_eq!(diagnostic.labels[1].range, 18..25);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn cannot_reduce_has_diagnostic_details() {
        let error = CannotReduce {
            str: "items".into(),
            var_type: var_type!([int]),
        };

        assert!(error.to_string().contains("An iterator is required"));

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Cannot reduce this value");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("cannot reduce `items` because it has type [int]")
        );
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(10..15);
        assert_eq!(diagnostic.message, "Cannot reduce this value");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.labels[0].range, 10..15);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn invalid_reduce_function_has_diagnostic_details() {
        let error = InvalidReduceFunction {
            given_type: Type::Int,
            expected_type: var_type!((any, int)->any),
        };

        assert!(error.to_string().contains("Invalid reducer type int"));

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Invalid reduction function");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("reducer has type int; expected a function compatible with (any, int)->any")
        );
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(12..13);
        assert_eq!(diagnostic.message, "Invalid reduction function");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.labels[0].range, 12..13);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn not_a_function_has_diagnostic_details() {
        let error = NotAFunction {
            ins: "count".into(),
            value_type: Type::Int,
        };

        assert!(error.to_string().contains("of type int"));

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Value is not a function");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("`count` has type int, which is not a function")
        );
        assert_eq!(error.notes().len(), 1);

        let diagnostic = error.diagnostic(0..5);
        assert_eq!(diagnostic.message, "Value is not a function");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.notes.len(), 1);
    }

    #[test]
    fn invalid_index_type_has_diagnostic_details() {
        let error = InvalidIndexType {
            ins: "2.5".into(),
            given_type: Type::Float,
            index_range: 16..19,
            operand_range: Some(0..16),
        };

        assert!(error.to_string().contains("indexing requires int"));

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Invalid index type");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("index `2.5` has type float; expected int")
        );
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(16..19);
        assert_eq!(diagnostic.message, "Invalid index type");
        assert_eq!(diagnostic.labels.len(), 2);
        assert_eq!(diagnostic.labels[1].range, 0..16);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn invalid_index_operand_has_diagnostic_details() {
        let error = InvalidIndexOperand {
            ins: "(1, 2)".into(),
            var_type: var_type!((int, int)),
        };

        assert!(
            error
                .to_string()
                .contains("indexing requires string or array")
        );

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Invalid indexing operand");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("cannot index into `(1, 2)` ((int, int))")
        );
        assert_eq!(error.notes().len(), 1);

        let diagnostic = error.diagnostic(0..6);
        assert_eq!(diagnostic.message, "Invalid indexing operand");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.notes.len(), 1);
    }

    #[test]
    fn cannot_tuple_access_has_diagnostic_details() {
        let error = CannotTupleAccess {
            ins: "value".into(),
            var_type: Type::Int,
        };

        assert!(
            error
                .to_string()
                .contains("Only accessing elements of tuple")
        );

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Cannot access tuple element");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("cannot access a tuple element of `value` because it has type int")
        );
        assert_eq!(error.notes().len(), 1);

        let diagnostic = error.diagnostic(0..5);
        assert_eq!(diagnostic.message, "Cannot access tuple element");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.notes.len(), 1);
    }

    #[test]
    fn cannot_tuple_access_suggests_indexing_for_arrays_and_strings() {
        for var_type in [var_type!([int]), Type::String] {
            let error = Error::from(CannotTupleAccess {
                ins: "value".into(),
                var_type,
            });

            assert_eq!(error.notes().len(), 2);
            assert!(error.notes()[1].contains("use indexing (`value[index]`)"));
        }
    }

    #[test]
    fn cannot_slice_has_diagnostic_details() {
        let error = CannotSlice {
            ins: "value".into(),
            var_type: Type::Int,
        };

        assert!(
            error
                .to_string()
                .contains("Only variables of type string | [any] can be sliced")
        );

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Cannot slice this value");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("cannot slice `value` because it has type int")
        );
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(0..5);
        assert_eq!(diagnostic.message, "Cannot slice this value");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn missing_struct_field_has_diagnostic_details() {
        let error = MissingStructField {
            struct_ident: "person".into(),
            field_ident: "age".into(),
            struct_type: var_type!(struct{name: string}),
            struct_range: 0..6,
            field_range: 7..10,
        };

        assert!(error.to_string().contains("has no field `age`"));

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Missing struct field");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("struct field `age` does not exist on 'person'")
        );
        assert_eq!(error.notes().len(), 1);

        let diagnostic = error.diagnostic(7..10);
        assert_eq!(diagnostic.message, "Missing struct field");
        assert_eq!(diagnostic.labels.len(), 2);
        assert_eq!(diagnostic.labels[1].range, 0..6);
        assert_eq!(diagnostic.notes.len(), 1);
    }

    #[test]
    fn invalid_condition_has_diagnostic_details() {
        let error = InvalidCondition {
            ins: "value".into(),
            var_type: Type::Int,
        };

        assert!(
            error
                .to_string()
                .contains("control-flow conditions must be bool")
        );

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Invalid condition type");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("condition `value` has type int; expected bool")
        );
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(20..25);
        assert_eq!(diagnostic.message, "Invalid condition type");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn invalid_tuple_index_has_diagnostic_details() {
        let error = InvalidTupleIndex {
            index: 2,
            ins: "(1, 2)".into(),
            len: 2,
            tuple_type: var_type!(int, int),
            index_range: 10..11,
            tuple_range: 0..7,
        };

        assert!(error.to_string().contains("Cannot access tuple element 2"));

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Tuple index out of bounds");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("tuple index 2 is out of bounds")
        );
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(10..11);
        assert_eq!(diagnostic.message, "Tuple index out of bounds");
        assert_eq!(diagnostic.labels.len(), 2);
        assert_eq!(diagnostic.labels[1].range, 0..7);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn unknown_function_parameters_has_diagnostic_details() {
        let function_type = var_type!((int) -> int | (int | float, float | string) -> #None);
        let error = UnknownFunctionParameters {
            ident: "f".into(),
            function_type,
        };

        assert!(
            error
                .to_string()
                .contains("Cannot determine parameter types")
        );

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Unknown function parameters");
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(20..21);
        assert_eq!(diagnostic.message, "Unknown function parameters");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn invalid_unary_operation_has_diagnostic_details() {
        let error = InvalidUnaryOperation {
            ins: "7.5".into(),
            op: UnaryOperator::UnaryMinus,
            expected: var_type!(int | float),
            given: Type::String,
        };

        assert!(error.to_string().contains("Cannot apply prefix operator"));

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Invalid unary operation");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("cannot apply operator `-` to `7.5` (string)")
        );
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(20..23);
        assert_eq!(diagnostic.message, "Invalid unary operation");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn invalid_array_length_has_diagnostic_details() {
        let error = InvalidArrayLength {
            ins: "true".into(),
            given_type: Type::Bool,
        };

        assert!(error.to_string().contains("array length"));

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Invalid array length");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("array length `true` has type bool, expected int")
        );
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(20..24);
        assert_eq!(diagnostic.message, "Invalid array length");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn invalid_mut_initialization_has_diagnostic_details() {
        let error = InvalidMutInitialization {
            declared: Type::Int,
            given: "true".into(),
            given_type: Type::Bool,
            declared_range: 10..13,
        };

        assert!(error.to_string().contains("Mutable value declared as int"));

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Invalid mutable initialization");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("initialized with true (bool) but declared as int")
        );
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(20..24);
        assert_eq!(diagnostic.message, "Invalid mutable initialization");
        assert_eq!(diagnostic.labels.len(), 2);
        assert_eq!(diagnostic.labels[1].range, 10..13);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn invalid_unary_type_filter_has_diagnostic_details() {
        let error = InvalidTypeFilter {
            iterator_type: Type::Int,
            filter_type: Type::String,
            filter_type_range: 10..16,
        };

        assert!(error.to_string().contains("type filter `?string`"));

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Invalid type filter");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("cannot apply type filter `?string` to int; expected an iterator")
        );
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(20..21);
        assert_eq!(diagnostic.message, "Invalid type filter");
        assert_eq!(diagnostic.labels.len(), 2);
        assert_eq!(diagnostic.labels[1].range, 10..16);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn invalid_binary_operation_has_long_display_and_short_diagnostic_message() {
        let error = InvalidBinaryOperation {
            lhs: Type::Bool,
            op: BinOperator::Add,
            rhs: Type::Int,
        };

        assert!(
            error
                .to_string()
                .contains("Cannot apply operator + to operands")
        );

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Invalid binary operation");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("cannot apply `+` to bool and int")
        );
        assert_eq!(error.notes().len(), 2);

        let diagnostic = error.diagnostic(20..33);
        assert_eq!(diagnostic.message, "Invalid binary operation");
        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn wrong_number_of_arguments_has_diagnostic_details() {
        let error = WrongNumberOfArguments {
            function: "f".into(),
            expected_arguments: 2,
            given_arguments: 3,
            function_range: Some(0..1),
        };

        assert_eq!(error.to_string(), "f expected 2 arguments, but received 3");

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Wrong number of arguments");
        assert_eq!(error.primary_label().as_deref(), Some("3 arguments given"));
        assert_eq!(error.notes().len(), 1);

        let diagnostic = error.diagnostic(10..15);
        assert_eq!(diagnostic.message, "Wrong number of arguments");
        assert_eq!(diagnostic.labels.len(), 2);
        assert_eq!(diagnostic.labels[0].range, 10..15);
        assert_eq!(diagnostic.labels[1].range, 0..1);
        assert_eq!(diagnostic.notes.len(), 1);
    }

    #[test]
    fn wrong_return_has_long_display_and_short_diagnostic_message() {
        let error = WrongReturn {
            function_name: None,
            function_return_type: Type::Int,
            returned: Type::String,
            function_return_type_range: Some(10..13),
        };

        assert!(error.to_string().contains("declared to return int"));

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Wrong return type");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("returned string but function expects int")
        );
        assert_eq!(error.notes().len(), 2);
        assert_eq!(error.labels(20..33).len(), 2);

        let diagnostic = error.diagnostic(20..33);
        assert_eq!(diagnostic.message, "Wrong return type");
        assert_eq!(diagnostic.labels.len(), 2);
        assert_eq!(diagnostic.labels[1].range, 10..13);
        assert_eq!(diagnostic.notes.len(), 2);
    }

    #[test]
    fn missing_return_has_long_display_and_short_diagnostic_message() {
        let error = MissingReturn {
            function_name: None,
            return_type: Type::Int,
            return_type_range: 10..13,
        };

        assert!(
            error
                .to_string()
                .contains("may exit without returning any value")
        );
        assert!(error.to_string().contains("add return statement"));

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Missing return");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("function may exit without returning int")
        );

        let diagnostic = error.diagnostic(20..20);
        assert_eq!(diagnostic.message, "Missing return");
    }

    #[test]
    fn wrong_number_of_arguments_handles_zero_expected() {
        let error = WrongNumberOfArguments {
            function: "f".into(),
            expected_arguments: 0,
            given_arguments: 1,
            function_range: None,
        };

        assert_eq!(error.to_string(), "f expected 0 arguments, but received 1");
    }

    #[test]
    fn wrong_argument_has_diagnostic_details() {
        let error = WrongArgument {
            function: "f".into(),
            param: Param {
                name: "count".into(),
                var_type: Type::Int,
            },
            given: "true".into(),
            given_type: Type::Bool,
            function_range: Some(0..1),
        };

        assert!(
            error
                .to_string()
                .contains("Argument count of function f must be int")
        );

        let error = Error::from(error);
        assert_eq!(error.short_message(), "Wrong argument type");
        assert_eq!(
            error.primary_label().as_deref(),
            Some("argument has type bool")
        );
        assert_eq!(error.notes().len(), 1);

        let diagnostic = error.diagnostic(10..14);
        assert_eq!(diagnostic.message, "Wrong argument type");
        assert_eq!(diagnostic.labels.len(), 2);
        assert_eq!(diagnostic.labels[0].range, 10..14);
        assert_eq!(diagnostic.labels[1].range, 0..1);
        assert_eq!(diagnostic.notes.len(), 1);
    }
}
