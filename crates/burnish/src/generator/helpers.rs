use std::{collections::HashMap, env::current_exe, process::Command};

use inkwell::{builder::Builder, context::Context, module::Module, types::{BasicMetadataTypeEnum, BasicType, BasicTypeEnum, StringRadix}, values::{BasicMetadataValueEnum, BasicValueEnum}};

use crate::parser::{Construct, Expression, Field, Operation};

fn expression<'ctx>(
    builder: &Builder<'ctx>,
    map: &mut HashMap<&String, BasicValueEnum<'ctx>>,
    module: &Module<'ctx>,
    target: &str,
    this: &Expression,
    r#type: BasicTypeEnum<'ctx>
) -> BasicValueEnum<'ctx> {
    match this {
        Expression::Binary { left, right, operation } => match operation {
            Operation::Add => builder.build_int_add(expression(builder, map, module, target, left, r#type).into_int_value(), expression(builder, map, module, target, right, r#type).into_int_value(), "").unwrap().into()
        },
        Expression::Call { arguments, name } => {
            if cfg!(feature = "intrinsics") && let Some(name) = name.strip_prefix("intrinsics::") {
                return intrinsic(arguments, builder, map, module, name, target, r#type);
            }

            let function = module.get_function(name).unwrap();
            
            let arguments: Vec<BasicMetadataValueEnum<'_>> = arguments.iter().zip(function.get_type().get_param_types()).map(|(argument, r#type)| expression(builder, map, module, target, argument, r#type.try_into().unwrap()).into()).collect();
            
            builder.build_call(function, &arguments, "").unwrap().try_as_basic_value().unwrap_basic()
        },
        Expression::Literal(literal) => value(r#type, literal),
        Expression::Name(name) => map.get(name).unwrap().clone()
    }
}

// Function Body
pub(super) fn fb<'ctx>(
    builder: Builder<'ctx>,
    constructs: &Vec<Construct>,
    context: &'ctx Context,
    module: &Module<'ctx>,
    target: &str
) {
    for construct in constructs.iter().filter(|construct| matches!(construct, Construct::Function { .. })) {
        match construct {
            Construct::Function { body, name, parameters, .. } => {
                let function = module.get_function(name).unwrap();
                
                let block = context.append_basic_block(function, "");
                builder.position_at_end(block);

                let mut map: HashMap<&String, BasicValueEnum<'_>> = HashMap::new();
                for (Field { name, .. }, value) in parameters.iter().zip(function.get_param_iter()) {
                    map.insert(name, value);
                }

                for construct in body {
                    match construct {
                        Construct::Return(value) => {
                            match value {
                                Some(value) => {
                                    let r#type = function.get_type().get_return_type().unwrap();
                                    
                                    builder.build_return(Some(&expression(&builder, &mut map, module, target, value, r#type))).unwrap()
                                },
                                None => builder.build_return(None).unwrap()
                            };
                        },
                        Construct::Variable { name, r#type: tn, value, .. } => {
                            let value = expression(&builder, &mut map, module, target, value, r#type(context, tn.as_ref().unwrap()));
                            
                            map.insert(name, value);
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

fn intrinsic<'ctx>(
    arguments: &Vec<Expression>,
    builder: &Builder<'ctx>,
    map: &mut HashMap<&String, BasicValueEnum<'ctx>>,
    module: &Module<'ctx>,
    name: &str,
    target: &str,
    r#type: BasicTypeEnum<'ctx>
) -> BasicValueEnum<'ctx> {
    let context = module.get_context();

    match name {
        "exit" => match target {
            "x86_64-linux" => {
                let code = expression(builder, map, module, target, &arguments[0], context.i32_type().into()).into_int_value();
                let code = builder.build_int_s_extend(code, context.i64_type(), "").unwrap();
                
                let ty = context.void_type().fn_type(&[context.i64_type().into(), context.i64_type().into()], false);
                let asm = context.create_inline_asm(ty, "syscall".to_string(), "{rax},{rdi},~{rcx},~{r11},~{memory}".to_string(), true, false, None, false);
                
                builder.build_indirect_call(ty, asm, &[context.i64_type().const_int(231, false).into(), code.into()], "").unwrap();
                builder.build_unreachable().unwrap();
            }
            _ => todo!("{} intrinsic not yet supported on {}", name, target)
        }
        _ => panic!("{} is not an intrinsic", name)
    }
    
    // Nothing reads this
    r#type.const_zero()
}

pub(super) fn link(
    name: &str,
    os: &str
) {
    let main = format!("{}::main", name);
    
    let mut command = Command::new(current_exe().unwrap().with_file_name("lld"));
    let status = match os {
        "linux" => command.args([
            "-flavor", "gnu",
            "target/main.obj",
            "-e", main.as_str(),
            "-o", "target/main"
        ]),
        "macos" => todo!("Linking for macos"),
        "windows" => command.args([
            "-flavor", "link",
            "target/main.obj",
            &format!("/entry:{}", main),
            "/nodefaultlib",
            "/out:target/main.exe",
            "/subsystem:console"
        ]),
        _ => unreachable!()
    }.status().unwrap();
    assert!(status.success(), "Linking failed");
}

fn r#type<'ctx>(
    context: &'ctx Context,
    name: &str
) -> BasicTypeEnum<'ctx> {
    match name {
        "signed32" => context.i32_type().into(),
        _ => panic!("Not a type")
    }
}

fn value<'ctx>(
    r#type: BasicTypeEnum<'ctx>,
    value: &String
) -> BasicValueEnum<'ctx> {
    match r#type {
        BasicTypeEnum::IntType(int) => int.const_int_from_string(&value, StringRadix::Decimal).unwrap().into(),
        // For now
        _ => unreachable!()
    }
}