use super::{Array, Type, Variable};
use crate::{self as simplesl, ExecError, interpreter::VariableMap};
use duplicate::duplicate_item;
use simplesl_macros::var_type;
use std::{io, sync::Arc};

pub trait TypeOf {
    fn type_of() -> Type;
}

impl TypeOf for () {
    fn type_of() -> Type {
        Type::none()
    }
}

#[duplicate_item(T; [bool]; [Result<bool, ExecError>])]
impl TypeOf for T {
    fn type_of() -> Type {
        Type::Bool
    }
}

#[duplicate_item(T; [i64]; [usize]; [u32]; [Result<i64, ExecError>];
    [Result<usize, ExecError>]; [Result<u32, ExecError>]; [isize])]
impl TypeOf for T {
    fn type_of() -> Type {
        Type::Int
    }
}

#[duplicate_item(T; [f64]; [Result <f64, ExecError>])]
impl TypeOf for T {
    fn type_of() -> Type {
        Type::Float
    }
}

#[duplicate_item(T; [&str]; [Arc<str>]; [String]; [Result<Arc<&str>, ExecError>];
    [Result<Arc<str>, ExecError>]; [Result<String, ExecError>]; [&Arc<str>];)]
impl TypeOf for T {
    fn type_of() -> Type {
        Type::String
    }
}

#[duplicate_item(T; [Arc<Array>]; [Array]; [&Array]; [&[Variable]];
    [Result<Arc<Array>, ExecError>]; [Result<Array, ExecError>]; [Result<&Array, ExecError>];
    [Result<&[Variable], ExecError>]; 
)]
impl TypeOf for T {
    fn type_of() -> Type {
        var_type!([any])
    }
}

#[duplicate_item(T; [&Variable]; [Variable]; [Result<&Variable, ExecError>]; [Result<Variable, ExecError>])]
impl TypeOf for T {
    fn type_of() -> Type {
        var_type!(any)
    }
}

impl<T: TypeOf, S: TypeOf> TypeOf for Result<T, S> {
    fn type_of() -> Type {
        let ok = T::type_of();
        let ok = if ok.matches(&Type::none()) {
            var_type!(#Ok)
        } else {
            var_type!(#Ok(ok))
        };
        let err = S::type_of();
        let err = if err.matches(&Type::none()) {
            var_type!(#Err)
        } else {
            var_type!(#Err(err))
        };
        var_type!(ok | err)
    }
}

impl TypeOf for io::Error {
    fn type_of() -> Type {
        var_type!(struct {
            error_code: int,
            msg: string
        })
    }
}

impl TypeOf for Option<bool> {
    fn type_of() -> Type {
        var_type!(bool | #None)
    }
}

#[duplicate_item(T; [Option<i64>]; [Option<u32>]; [Option<i32>]; [Option<usize>]; [Option<isize>])]
impl TypeOf for T {
    fn type_of() -> Type {
        var_type!(int | #None)
    }
}

impl TypeOf for Option<f64> {
    fn type_of() -> Type {
        var_type!(float | #None)
    }
}

impl TypeOf for Option<String> {
    fn type_of() -> Type {
        var_type!(string | #None)
    }
}

impl TypeOf for Option<Variable> {
    fn type_of() -> Type {
        var_type!(any)
    }
}

#[duplicate_item(T; [VariableMap]; [&VariableMap];)]
impl TypeOf for T {
    fn type_of() -> Type {
        var_type!(struct{})
    }
}

impl TypeOf for Result<i64, std::num::ParseIntError> {
    fn type_of() -> Type {
        var_type!(#Ok(int)|#Err(string))
    }
}

impl TypeOf for Result<f64, std::num::ParseFloatError> {
    fn type_of() -> Type {
        var_type!(#Ok(float)|#Err(string))
    }
}
