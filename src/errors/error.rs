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
use match_any::match_any;
use pest::error::InputLocation;
use simplesl_parser::Rule;
use std::ops::Range;

mod diagnostic;
mod types;

#[cfg(test)]
mod tests;

pub use types::*;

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
