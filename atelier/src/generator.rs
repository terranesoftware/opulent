use std::{path::Path, process::Command};

use inkwell::{OptimizationLevel, context::Context, module::Module, targets::{CodeModel, FileType, InitializationConfig, RelocMode, Target, TargetMachine, TargetTriple}, types::{BasicMetadataTypeEnum, BasicType, BasicTypeEnum}};

use crate::parser::Construct;

// Function Declaration
fn fd<'ctx>(
    constructs: &Vec<Construct>,
    context: &'ctx Context,
    module: &Module<'ctx>
) {
    for construct in constructs {
        match construct {
            Construct::Function { name, parameters, r#return, .. } => {
                let param_types: Vec<BasicMetadataTypeEnum<'_>> = parameters.iter().map(|parameter| r#type(context, &parameter.r#type).into()).collect();
                let ty = match r#return {
                    Some(name) => r#type(context, name).fn_type(&param_types, false),
                    None => context.void_type().fn_type(&param_types, false)
                };
                
                module.add_function(name, ty, None);
            },
            // The parser should've handled this
            _ => unreachable!()
        }
    }
}

pub(super) fn generate(constructs: Vec<Construct>) {
    let context = Context::create();
    
    let builder = context.create_builder();
    let module = context.create_module("helloworld");

    fd(&constructs, &context, &module);

    let add = module.get_function("add").unwrap();
    let i32 = context.i32_type();
    let main = module.get_function("main").unwrap();
    
    let block = context.append_basic_block(main, "");
    builder.position_at_end(block);
    let result = builder.build_call(add, &[
        i32.const_int(5, false).into(),
        i32.const_int(6, false).into()
    ], "").unwrap().try_as_basic_value().unwrap_basic();
    builder.build_return(Some(&result)).unwrap();
    
    let block = context.append_basic_block(add, "");
    builder.position_at_end(block);
    let (a, b) = (add.get_nth_param(0).unwrap().into_int_value(), add.get_nth_param(1).unwrap().into_int_value());
    let sum = builder.build_int_add(a, b, "").unwrap();
    builder.build_return(Some(&sum)).unwrap();

    Target::initialize_x86(&InitializationConfig::default());

    let triple = TargetMachine::normalize_triple(&TargetTriple::create("x86_64-windows-msvc"));
    let target = Target::from_triple(&triple).unwrap();

    let machine = target.create_target_machine(&triple, "", "", OptimizationLevel::Default, RelocMode::Default, CodeModel::Default).unwrap();

    module.set_triple(&triple);
    module.set_data_layout(&machine.get_target_data().get_data_layout());

    module.verify().unwrap();
    println!("{}", module.print_to_string().to_string());

    machine.write_to_file(&module, FileType::Object, Path::new("main.obj")).unwrap();

    let status = Command::new("lld-link").args([
        "main.obj",
        "/entry:main",
        "/nodefaultlib",
        "/out:main.exe",
        "/subsystem:console"
    ]).status().unwrap();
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