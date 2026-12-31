use crate::{BinOperator, function::Param, unary_operator::UnaryOperator, variable::Type};
use derive_more::Display;
use std::{fmt, ops::Range, sync::Arc};

#[derive(Debug, Display)]
#[display("{_0}")]
pub struct InvalidStringEscape(pub unescaper::Error);

impl InvalidStringEscape {
    pub fn primary_label(&self) -> String {
        match &self.0 {
            unescaper::Error::IncompleteStr(_) => "incomplete escape sequence".to_string(),
            unescaper::Error::InvalidChar { .. } => "invalid escape sequence".to_string(),
            unescaper::Error::ParseIntError { .. } => "invalid numeric escape sequence".to_string(),
        }
    }
}

impl PartialEq for InvalidStringEscape {
    fn eq(&self, other: &Self) -> bool {
        self.0.to_string() == other.0.to_string()
    }
}

impl Eq for InvalidStringEscape {}

impl From<unescaper::Error> for InvalidStringEscape {
    fn from(error: unescaper::Error) -> Self {
        Self(error)
    }
}

impl std::error::Error for InvalidStringEscape {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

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
