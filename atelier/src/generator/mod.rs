mod helpers;

use std::{env::set_current_dir, fs::{create_dir_all, read_to_string}, path::Path, process::Command};

use inkwell::{OptimizationLevel, context::Context, targets::{CodeModel, FileType, InitializationConfig, RelocMode, Target, TargetMachine, TargetTriple}};
use toml::{Table, from_str};

use crate::{generator::helpers::{fb, fd}, parser::Construct};

pub(super) fn generate(constructs: Vec<Construct>) {
    let context = Context::create();
    
    let builder = context.create_builder();

    let chalice = read_to_string("chalice.toml").unwrap();
    let table = from_str::<Table>(&chalice).unwrap();
    let module = context.create_module(table["name"].as_str().unwrap());

    fd(&constructs, &context, &module);
    fb(builder, &constructs, &context, &module);

    Target::initialize_x86(&InitializationConfig::default());

    let triple = TargetMachine::normalize_triple(&TargetTriple::create("x86_64-windows-msvc"));
    let target = Target::from_triple(&triple).unwrap();

    let machine = target.create_target_machine(&triple, "", "", OptimizationLevel::Default, RelocMode::Default, CodeModel::Default).unwrap();

    module.set_triple(&triple);
    module.set_data_layout(&machine.get_target_data().get_data_layout());

    module.verify().unwrap();
    println!("{}", module.print_to_string().to_string());

    create_dir_all("target").unwrap();
    set_current_dir("target").unwrap();
    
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