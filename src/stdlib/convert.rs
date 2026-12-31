use crate as simplesl;
use simplesl_macros::export;

#[export(Convert)]
mod inner {
    pub use crate::variable::Variable;

    pub fn to_float(#[var_type(int|float)] value: &Variable) -> f64 {
        match value {
            Variable::Int(value) => *value as f64,
            Variable::Float(value) => *value,
            _ => unreachable!("value required to be int | float"),
        }
    }

    pub fn to_int(#[var_type(int|float)] value: &Variable) -> i64 {
        match value {
            Variable::Int(value) => *value,
            Variable::Float(value) => *value as i64,
            _ => unreachable!("value required to be int | float"),
        }
    }

    pub fn parse_int(string: &str) -> Result<i64, std::num::ParseIntError> {
        string.parse::<i64>()
    }

    pub fn parse_float(string: &str) -> Result<f64, std::num::ParseFloatError> {
        string.parse::<f64>()
    }

    pub fn to_string(variable: &Variable) -> String {
        variable.to_string()
    }
}
