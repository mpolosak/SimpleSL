use super::*;
use crate as simplesl;
use crate::{BinOperator, function::Param, unary_operator::UnaryOperator, variable::Type};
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

    let error = Error::InvalidStringEscape(error.into());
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
    let incomplete = Error::InvalidStringEscape(unescaper::unescape("\\x0").unwrap_err().into());
    let invalid_number =
        Error::InvalidStringEscape(unescaper::unescape("\\xGG").unwrap_err().into());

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
