use crate::Source;
use codespan_reporting::{
    files::{Error as FilesError, SimpleFile},
    term::{
        self,
        termcolor::{ColorChoice, StandardStream},
    },
};
use derive_more::{Display, From};
use itertools::join;
use pest::error::InputLocation;
use simplesl_parser::Rule;
use std::ops::Range;

mod diagnostic;
mod types;

#[cfg(test)]
mod tests;

pub use types::*;

#[derive(Debug, Display, PartialEq, Eq)]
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

#[derive(Debug, Display, PartialEq, Eq)]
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

#[derive(Debug, From, Display, PartialEq, Eq)]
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
    InvalidStringEscape(InvalidStringEscape),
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
    #[from(SetPatternNotMatched)]
    SetPatternNotMatched(Box<SetPatternNotMatched>),
    #[from]
    InvalidArrayLength(InvalidArrayLength),
    #[from]
    NotAFunction(NotAFunction),
    #[from(WrongArgument)]
    WrongArgument(Box<WrongArgument>),
    #[from]
    InvalidCondition(InvalidCondition),
    #[from]
    InvalidMutInitialization(InvalidMutInitialization),
    #[from]
    ErrorsWithSource(ErrorsWithSource),
}

impl std::error::Error for Error {}
