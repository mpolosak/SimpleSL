use super::Instruction;
use crate::{
    errors::ErrorWithRange,
    instruction::{module, panic::Panic, parsing_context::ParsingContext},
    range_from_pest_span,
    variable::from_str::string_from_pair,
};
use pest::iterators::Pair;
use simplesl_parser::Rule;

pub fn create_instruction(
    pair: Pair<Rule>,
    parsing_context: &ParsingContext,
    errors: &mut Vec<ErrorWithRange>,
) -> Instruction {
    let path_pair = pair.into_inner().next().unwrap();
    let path_range = range_from_pest_span(&path_pair.as_span());
    let path = match string_from_pair(path_pair) {
        Ok(path) => path,
        Err(error) => {
            errors.push(error);
            return Panic.into();
        }
    };
    let (instructions, layer) = match parsing_context.load(&path, errors) {
        Ok(i) => i,
        Err(error) => {
            errors.push(ErrorWithRange {
                error: error.into(),
                range: path_range,
            });
            return Panic {}.into();
        }
    };
    module::new(instructions, layer)
}
