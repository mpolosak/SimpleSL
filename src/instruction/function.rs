pub mod call;
use crate::{
    self as simplesl,
    errors::{ErrorWithRange, MissingReturn},
    function::{Body, Function as VarFunc, Param, Params},
    instruction::{
        local_variable::{FunctionInfo, LocalVariable, LocalVariableMap, LocalVariables},
        parsing_context::ParsingContext,
        recreate_instructions, BaseInstruction, Exec, ExecResult, Instruction, Recreate,
    },
    interpreter::Interpreter,
    range_from_pest_span,
    variable::{ReturnType, Type},
};
use pest::iterators::Pair;
use simplesl_macros::var_type;
use simplesl_parser::Rule;
use std::sync::Arc;

#[derive(Debug)]
pub struct Function {
    ident: Option<Arc<str>>,
    pub params: Params,
    body: Box<[Instruction]>,
    return_type: Type,
}

impl BaseInstruction for Function {}

impl Function {
    pub fn create_instruction(
        pair: Pair<Rule>,
        parsing_context: &ParsingContext,
        ident: Option<Arc<str>>,
        errors: &mut Vec<ErrorWithRange>,
    ) -> Instruction {
        let end = pair.as_span().end();
        let mut inner = pair.into_inner();
        let params_pair = inner.next().unwrap();
        let params = Params(params_pair.into_inner().map(Param::from).collect());
        let (return_type, return_type_range) = if matches!(inner.peek(), Some(pair)
            if pair.as_rule() == Rule::return_type_decl)
        {
            let return_type_decl = inner.next().unwrap();
            (
                Type::from(return_type_decl.clone().into_inner().next().unwrap()),
                range_from_pest_span(&return_type_decl.as_span()),
            )
        } else {
            (Type::none(), end..end)
        };
        let mut parsing_context = parsing_context.function_layer(
            LocalVariableMap::from(params.clone()),
            FunctionInfo::new(
                ident.clone(),
                return_type.clone(),
                (return_type != Type::none()).then_some(return_type_range.clone()),
            ),
        );
        if let Some(ident) = &ident {
            parsing_context.local_variables.insert(
                ident.clone(),
                LocalVariable::Function(params.clone(), return_type.clone()),
            );
        }
        let body = parsing_context.create_instructions(inner, errors);
        if !Type::none().matches(&return_type)
            && !body
                .iter()
                .map(ReturnType::return_type)
                .any(|var_type| var_type == Type::Never)
        {
            let error = MissingReturn {
                function_name: ident.clone(),
                return_type: return_type.clone(),
                return_type_range,
            }
            .into();
            let range = end..end;
            errors.push(ErrorWithRange { error, range });
        }
        Self {
            ident,
            params,
            body,
            return_type,
        }
        .into()
    }
}

impl Exec for Function {
    fn exec(&self, interpreter: &mut Interpreter) -> ExecResult {
        let mut fn_local_variables = LocalVariables::from_params(self.params.clone(), interpreter);
        if let Some(ident) = &self.ident {
            fn_local_variables.insert(
                ident.clone(),
                LocalVariable::Function(self.params.clone(), self.return_type.clone()),
            );
        }
        let body = recreate_instructions(&self.body, &mut fn_local_variables).into();
        Ok(VarFunc {
            ident: self.ident.clone(),
            params: self.params.clone(),
            body: Body::Lang(body),
            return_type: self.return_type.clone(),
        }
        .into())
    }
}

impl Recreate for Function {
    fn recreate(&self, local_variables: &mut LocalVariables) -> Instruction {
        let mut local_variables = local_variables.function_layer(
            self.params.clone().into(),
            FunctionInfo::new(None, self.return_type.clone(), None),
        );
        if let Some(ident) = &self.ident {
            local_variables.insert(
                ident.clone(),
                LocalVariable::Function(self.params.clone(), self.return_type.clone()),
            );
        }
        let body = recreate_instructions(&self.body, &mut local_variables);
        Self {
            ident: self.ident.clone(),
            params: self.params.clone(),
            body,
            return_type: self.return_type.clone(),
        }
        .into()
    }
}

impl ReturnType for Function {
    fn return_type(&self) -> Type {
        let params: Arc<[Type]> = self
            .params
            .iter()
            .map(|param| param.var_type.clone())
            .collect();
        let return_type = self.return_type.clone();
        var_type!(params -> return_type)
    }
}
