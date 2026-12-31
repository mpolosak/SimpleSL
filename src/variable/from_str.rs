use crate::{
    Error,
    errors::{CannotBeParsed, ErrorWithRange, IntegerOverflow, SetPatternNotMatched},
    instruction::pattern::Pattern,
    interpreter::VariableMap,
    range_from_pest_span,
    variable::{Array, TaggedValue, Type, Typed, Variable},
};
use itertools::Itertools;
use pest::{Parser, iterators::Pair};
use simplesl_parser::{Rule, SimpleSLParser, unexpected};
use std::{str::FromStr, sync::Arc};

impl FromStr for Variable {
    type Err = Vec<ErrorWithRange>;

    fn from_str(s: &str) -> Result<Self, Vec<ErrorWithRange>> {
        let s = s.trim();
        let mut parse = match SimpleSLParser::parse(Rule::only_var, s) {
            Ok(parse) => parse,
            Err(error) => return Err(Vec::from([error.into()])),
        };
        let pair = parse.next().unwrap();
        let mut errors = Vec::new();
        let variable = variable_from_pair(pair, &mut errors);
        if errors.is_empty() {
            return Ok(variable);
        }
        Err(errors)
    }
}

pub(crate) fn variable_from_pair(pair: Pair<Rule>, errors: &mut Vec<ErrorWithRange>) -> Variable {
    match pair.as_rule() {
        Rule::r#true => Variable::Bool(true),
        Rule::r#false => Variable::Bool(false),
        Rule::minus_int => {
            let pair = pair.into_inner().next().unwrap();
            let span = pair.as_span();
            parse_int(pair)
                .map(|value| Variable::Int(-value))
                .unwrap_or_else(|error| {
                    let span = range_from_pest_span(&span);
                    errors.push(ErrorWithRange { error, range: span });
                    Variable::Int(-1)
                })
        }
        Rule::int => {
            let span = pair.as_span();
            parse_int(pair).map(Variable::from).unwrap_or_else(|error| {
                let span = range_from_pest_span(&span);
                errors.push(ErrorWithRange { error, range: span });
                Variable::Int(0)
            })
        }
        Rule::minus_float => {
            let span = pair.as_span();
            let value = pair
                .as_str()
                .replace([' ', '_'], "")
                .parse::<f64>()
                .unwrap_or_else(|_| {
                    let span = range_from_pest_span(&span);
                    let error = CannotBeParsed {
                        input: pair.as_str().into(),
                    }
                    .into();
                    errors.push(ErrorWithRange { error, range: span });
                    -1.0
                });
            Variable::Float(value)
        }
        Rule::float => {
            let span = pair.as_span();
            let value = pair
                .as_str()
                .replace([' ', '_'], "")
                .parse::<f64>()
                .unwrap_or_else(|_| {
                    let span = range_from_pest_span(&span);
                    let error = CannotBeParsed {
                        input: pair.as_str().into(),
                    }
                    .into();
                    errors.push(ErrorWithRange { error, range: span });
                    0.0
                });
            Variable::Float(value)
        }
        Rule::string => string_from_pair(pair)
            .unwrap_or_else(|error| {
                errors.push(error);
                String::new()
            })
            .into(),
        Rule::array_from_str => {
            let elements: Arc<[Variable]> = pair
                .into_inner()
                .map(|pair| variable_from_pair(pair, errors))
                .collect();
            let element_type = elements
                .iter()
                .map(Typed::as_type)
                .reduce(Type::concat)
                .unwrap_or(Type::Never);
            Array {
                element_type,
                elements,
            }
            .into()
        }
        Rule::array_repeat_from_str => {
            let mut inner = pair.into_inner();
            let value = variable_from_pair(inner.next().unwrap(), errors);
            let len_pair = inner.next().unwrap();
            let span = len_pair.as_span();
            let len = parse_int(len_pair).unwrap_or_else(|error| {
                let span = range_from_pest_span(&span);
                errors.push(ErrorWithRange { error, range: span });
                0
            });
            Array::new_repeat(value, len as usize).into()
        }
        Rule::tuple_from_str => {
            let elements = pair
                .into_inner()
                .map(|pair| variable_from_pair(pair, errors))
                .collect();
            Variable::Tuple(elements)
        }
        Rule::tagged_from_str => {
            let mut inner = pair.into_inner();
            let tag = inner.next().unwrap().as_str();
            let payload = inner.next().map(|pair| variable_from_pair(pair, errors));
            TaggedValue::new(tag, payload).into()
        }
        Rule::struct_from_str => {
            let mut vm = VariableMap::new();
            for (pattern, value) in pair.into_inner().tuples() {
                let pattern_range = range_from_pest_span(&pattern.as_span());
                let value_range = range_from_pest_span(&value.as_span());
                let value_str = value.as_str().into();
                let value = variable_from_pair(value, errors);
                let var_type = value.as_type();
                let pattern_str = pattern.as_str().into();
                let pattern = Pattern::create_instruction(pattern, &var_type, errors);
                if !pattern.matches_variable(&value) {
                    let error = SetPatternNotMatched {
                        ins: value_str,
                        var_type,
                        pattern: pattern_str,
                        value_range: Some(value_range),
                        pattern_range: Some(pattern_range.clone()),
                    }
                    .into();
                    errors.push(ErrorWithRange {
                        error,
                        range: pattern_range,
                    });
                }
                pattern.insert_variables_into_vm(&mut vm, value);
            }
            Variable::Struct(vm.into())
        }
        _ => {
            let span = range_from_pest_span(&pair.as_span());
            let error = CannotBeParsed {
                input: pair.as_str().into(),
            }
            .into();
            errors.push(ErrorWithRange { error, range: span });
            Variable::none()
        }
    }
}

pub(crate) fn string_from_pair(pair: Pair<Rule>) -> Result<String, ErrorWithRange> {
    let value_pair = pair.into_inner().next().unwrap();
    let value = value_pair.as_str();
    let value_range = range_from_pest_span(&value_pair.as_span());

    unescaper::unescape(value).map_err(|error| {
        let range = invalid_string_escape_range(value, value_range, &error);
        ErrorWithRange {
            error: Error::InvalidStringEscape(error.into()),
            range,
        }
    })
}

fn invalid_string_escape_range(
    value: &str,
    value_range: std::ops::Range<usize>,
    error: &unescaper::Error,
) -> std::ops::Range<usize> {
    let error_position = match error {
        unescaper::Error::IncompleteStr(position)
        | unescaper::Error::InvalidChar { pos: position, .. }
        | unescaper::Error::ParseIntError { pos: position, .. } => *position,
    };
    let mut escape_start = None;
    let mut error_end = value.len();

    for (char_index, (byte_index, character)) in value.char_indices().enumerate() {
        if character == '\\' && char_index <= error_position {
            escape_start = Some(byte_index);
        }
        if char_index == error_position {
            error_end = byte_index + character.len_utf8();
            break;
        }
    }

    let start = escape_start.unwrap_or_else(|| {
        value
            .char_indices()
            .nth(error_position)
            .map_or(value.len(), |(byte_index, _)| byte_index)
    });
    let end = error_end.max(start + 1).min(value.len());
    value_range.start + start..value_range.start + end
}

pub(crate) fn parse_int(pair: Pair<Rule>) -> Result<i64, Error> {
    let pair = pair.into_inner().next().unwrap();
    match pair.as_rule() {
        Rule::binary_int => parse_int_with_radix(pair, 2),
        Rule::octal_int => parse_int_with_radix(pair, 8),
        Rule::decimal_int => parse_int_with_radix(pair, 10),
        Rule::hexadecimal_int => parse_int_with_radix(pair, 16),
        rule => unexpected!(rule),
    }
}

fn parse_int_with_radix(pair: Pair<Rule>, radix: u32) -> Result<i64, Error> {
    let str = pair.as_str();
    let inner = pair
        .into_inner()
        .next()
        .unwrap()
        .as_str()
        .replace([' ', '_'], "");
    i64::from_str_radix(&inner, radix).map_err(|_| {
        IntegerOverflow {
            literal: str.into(),
        }
        .into()
    })
}

#[cfg(test)]
mod tests {
    use crate as simplesl;
    use crate::errors::{SelfContradictoryPattern, SetPatternNotMatched};
    use crate::variable::TaggedValue;
    use crate::variable::{Array, Type, Variable};
    use proptest::prelude::*;
    use simplesl_macros::var_type;
    use std::{collections::HashMap, str::FromStr};

    #[test]
    fn from_str() {
        assert_eq!(Variable::from_str("true"), Ok(Variable::Bool(true)));
        assert_eq!(Variable::from_str("false"), Ok(Variable::Bool(false)));
        assert_eq!(
            Variable::from_str("#Ok(5)"),
            Ok(TaggedValue {
                tag: "Ok".into(),
                payload: Some(Variable::Int(5))
            }
            .into())
        );
        assert_eq!(Variable::from_str(" 15"), Ok(Variable::Int(15)));
        assert_eq!(Variable::from_str(" -7"), Ok(Variable::Int(-7)));
        assert_eq!(Variable::from_str(" 1__00_5__"), Ok(Variable::Int(1005)));
        assert_eq!(Variable::from_str(" 0b111 "), Ok(Variable::Int(0b111)));
        assert_eq!(Variable::from_str(" 0b_1_11_ "), Ok(Variable::Int(0b111)));
        assert_eq!(Variable::from_str(" 0o176 "), Ok(Variable::Int(0o176)));
        assert_eq!(Variable::from_str(" 0o_17__6_ "), Ok(Variable::Int(0o176)));
        assert_eq!(Variable::from_str(" 0xFA6 "), Ok(Variable::Int(0xFA6)));
        assert_eq!(
            Variable::from_str(" 0x__FA___6___ "),
            Ok(Variable::Int(0xFA6))
        );
        assert_eq!(Variable::from_str(" 7.5 "), Ok(Variable::Float(7.5)));
        assert_eq!(Variable::from_str(" -5.0 "), Ok(Variable::Float(-5.0)));
        assert_eq!(Variable::from_str(" 5e25 "), Ok(Variable::Float(5e25)));
        assert_eq!(Variable::from_str(" 6E_25 "), Ok(Variable::Float(6E25)));
        assert_eq!(Variable::from_str(" 6E-25 "), Ok(Variable::Float(6E-25)));
        assert_eq!(Variable::from_str(" 6.5e-5 "), Ok(Variable::Float(6.5e-5)));
        assert_eq!(Variable::from_str("#None"), Ok(Variable::none()));
        assert_eq!(
            Variable::from_str(r#""print \"""#),
            Ok(Variable::String("print \"".into()))
        );
        assert!(Variable::from_str(r#""print" """#).is_err());
        assert_eq!(
            Variable::from_str("[14; 5]"),
            Ok(Array::new_repeat(Variable::Int(14), 5).into())
        );
        assert!(Variable::from_str("[14; 5.5]").is_err());
        assert_eq!(
            Variable::from_str("[45, 4, 3.5]"),
            Ok(Variable::from([
                Variable::Int(45),
                Variable::Int(4),
                Variable::Float(3.5)
            ]))
        );
        assert_eq!(Variable::from_str("[]"), Ok(Variable::from([])));
    }

    #[test]
    fn invalid_string_escape_range_points_to_escape() {
        let errors = Variable::from_str(r#""é\q""#).unwrap_err();
        assert_eq!(errors[0].range, 3..5);
        assert!(matches!(
            errors[0].error,
            crate::Error::InvalidStringEscape(_)
        ));

        let errors = Variable::from_str(r#""\xG0""#).unwrap_err();
        assert_eq!(errors[0].range, 1..5);
    }

    #[test]
    fn struct_from_str() {
        let empty_struct = Variable::Struct(HashMap::from([]).into());
        assert_eq!(Variable::from_str("struct{}"), Ok(empty_struct.clone()));
        assert_eq!(
            Variable::from_str("struct{a:=5}"),
            Ok(Variable::Struct(
                HashMap::from([("a".into(), Variable::Int(5))]).into()
            ))
        );
        assert_eq!(
            Variable::from_str("struct{a:int=5}"),
            Ok(Variable::Struct(
                HashMap::from([("a".into(), Variable::Int(5))]).into()
            ))
        );
        assert_eq!(
            Variable::from_str(r#"struct{a:="hello", b:=struct{}}"#),
            Ok(Variable::Struct(
                HashMap::from([
                    ("a".into(), Variable::String("hello".into())),
                    ("b".into(), empty_struct.clone())
                ])
                .into()
            ))
        );
        assert_eq!(
            Variable::from_str(r#"struct{(a, b):=("hello", struct{})}"#),
            Ok(Variable::Struct(
                HashMap::from([
                    ("a".into(), Variable::String("hello".into())),
                    ("b".into(), empty_struct)
                ])
                .into()
            ))
        );
        assert_eq!(
            Variable::from_str(r#"struct{(a, b, c):(int, float, any)=(5, 5.5, "")}"#),
            Ok(Variable::Struct(
                HashMap::from([
                    ("a".into(), Variable::Int(5)),
                    ("b".into(), Variable::Float(5.5)),
                    ("c".into(), Variable::String("".into()))
                ])
                .into()
            ))
        );
    }

    #[test]
    fn struct_from_str_pattern_not_matched() {
        let source = "struct{a:float=5}";
        assert_eq!(
            Variable::from_str(source).unwrap_err()[0].error,
            SetPatternNotMatched {
                ins: "5".into(),
                var_type: Type::Int,
                pattern: "a:float".into(),
                value_range: Some(15..16),
                pattern_range: Some(7..14),
            }
            .into()
        );
        let source = r#"struct{(a, b, c):(int, float, int)=(5, 5.5, "")}"#;
        assert_eq!(
            Variable::from_str(source).unwrap_err()[0].error,
            SetPatternNotMatched {
                ins: r#"(5, 5.5, "")"#.into(),
                var_type: var_type!((int, float, string)),
                pattern: "(a, b, c):(int, float, int)".into(),
                value_range: Some(35..47),
                pattern_range: Some(7..34),
            }
            .into()
        );
        let source = r#"struct{(a, b, c):=(5, 5.5)}"#;
        assert_eq!(
            Variable::from_str(source).unwrap_err()[0].error,
            SetPatternNotMatched {
                ins: r#"(5, 5.5)"#.into(),
                var_type: var_type!((int, float)),
                pattern: "(a, b, c):".into(),
                value_range: Some(18..26),
                pattern_range: Some(7..17),
            }
            .into()
        );
    }

    #[test]
    fn tuple_from_str() {
        assert_eq!(
            Variable::from_str(r#"(10, "45")"#).unwrap(),
            Variable::Tuple([10.into(), "45".into()].into())
        )
    }

    #[test]
    fn struct_from_str_self_contradictory_pattern() {
        assert_eq!(
            Variable::from_str("struct{(a, b):float=5}").unwrap_err()[0].error,
            SelfContradictoryPattern {
                pattern: "(a, b):float".into()
            }
            .into()
        );
        assert_eq!(
            Variable::from_str(r#"struct{(a, b, c):(int, float)=(5, 5.5, "")}"#).unwrap_err()[0]
                .error,
            SelfContradictoryPattern {
                pattern: "(a, b, c):(int, float)".into()
            }
            .into()
        );
    }
    proptest! {
        #[test]
        fn variable_from_str_doesnt_crash(s in "\\PC*"){
            let _ = Variable::from_str(&s);
        }

        #[test]
        fn variable_from_str_int(a: i64){
            assert_eq!(Variable::from_str(&a.to_string()), Ok(Variable::Int(a)))
        }

        #[test]
        fn variable_from_str_float(a: f64){
            assert_eq!(Variable::from_str(&format!("{a:?}")), Ok(Variable::Float(a)))
        }

        #[test]
        fn variable_from_str_string(s in "\\PC*"){
            assert_eq!(Variable::from_str(&format!("{:?}", Variable::String(s.clone().into()))), Ok(Variable::String(s.into())))
        }
    }
}
