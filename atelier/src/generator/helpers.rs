use std::collections::HashMap;

use inkwell::{builder::Builder, context::Context, module::Module, types::{BasicMetadataTypeEnum, BasicType, BasicTypeEnum}, values::{BasicMetadataValueEnum, BasicValueEnum}};

use crate::parser::{Construct, Expression, Field, Operation};

fn expression<'ctx>(
    builder: &Builder<'ctx>,
    map: &mut HashMap<&String, BasicValueEnum<'ctx>>,
    module: &Module<'ctx>,
    this: &Expression
) -> BasicValueEnum<'ctx> {
    match this {
        Expression::Binary { left, right, operation } => match operation {
            Operation::Add => builder.build_int_add(expression(builder, map, module, left).into_int_value(), expression(builder, map, module, right).into_int_value(), "").unwrap().into()
        },
        Expression::Call { arguments, name } => {
            let arguments: Vec<BasicMetadataValueEnum<'_>> = arguments.iter().map(|argument| expression(builder, map, module, argument).into()).collect();
            
            builder.build_call(module.get_function(name).unwrap(), &arguments, name).unwrap().try_as_basic_value().unwrap_basic()
        },
        Expression::Literal(literal) => todo!(),
        Expression::Name(name) => todo!()
    }
}

// Function Body
fn fb<'ctx>(
    builder: Builder<'ctx>,
    constructs: &Vec<Construct>,
    context: &'ctx Context,
    module: &Module<'ctx>
) {
    for construct in constructs.iter().filter(|construct| matches!(construct, Construct::Function { .. })) {
        match construct {
            Construct::Function { body, name, parameters, .. } => {
                let function = module.get_function(name).unwrap();
                
                let block = context.append_basic_block(function, "");
                builder.position_at_end(block);

                let mut map: HashMap<&String, BasicValueEnum<'_>> = HashMap::new();
                for (Field { name, .. }, value) in parameters.iter().zip(function.get_param_iter()) {
                    map.insert(name, value).unwrap();
                }

                for construct in body {
                    match construct {
                        Construct::Return(value) => {
                            match value {
                                Some(value) => builder.build_return(Some(&expression(&builder, &mut map, module, value))).unwrap(),
                                None => builder.build_return(None).unwrap()
                            };
                        },
                        Construct::Variable { name, value, .. } => {
                            let value = expression(&builder, &mut map, module, value);
                            
                            map.insert(name, value).unwrap();
                        },
                        _ => unreachable!()
                    }
                }
            }
            _ => unreachable!()
        }
    }
}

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