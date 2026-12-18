use inkwell::{context::Context, module::Module, types::{BasicMetadataTypeEnum, BasicType, BasicTypeEnum}};

use crate::parser::Construct;

// Function Declaration
pub(super) fn fd<'ctx>(
    constructs: &Vec<Construct>,
    context: &'ctx Context,
    module: &Module<'ctx>
) {
    for construct in constructs.iter().filter(|construct| matches!(construct, Construct::Function { .. })) {
        match construct {
            Construct::Function { name, parameters, r#return, .. } => {
                let param_types: Vec<BasicMetadataTypeEnum<'_>> = parameters.iter().map(|parameter| r#type(context, &parameter.r#type).into()).collect();
                let ty = match r#return {
                    Some(name) => r#type(context, name).fn_type(&param_types, false),
                    None => context.void_type().fn_type(&param_types, false)
                };
                
                module.add_function(name, ty, None);
            },
            _ => unreachable!()
        }
    }
}

pub(super) fn r#type<'ctx>(
    context: &'ctx Context,
    name: &str
) -> BasicTypeEnum<'ctx> {
    match name {
        "signed32" => context.i32_type().into(),
        _ => panic!("Not a type")
    }
}