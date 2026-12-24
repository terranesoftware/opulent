mod helpers;
use helpers::{fb, fd};

use std::{env::current_exe, fs::create_dir_all, path::Path, process::Command};

use inkwell::{OptimizationLevel, context::Context, targets::{CodeModel, FileType, InitializationConfig, RelocMode, Target, TargetMachine, TargetTriple}};

use crate::parser::Construct;

pub(super) fn generate(
    constructs: Vec<Construct>,
    name: &str,
    target: &str
) {
    let context = Context::create();
    
    let builder = context.create_builder();
    let module = context.create_module(name);

    fd(&constructs, &context, &module);
    fb(builder, &constructs, &context, &module);

    let (architecture, os) = target.split_once('-').unwrap();

    let config = InitializationConfig::default();
    match architecture {
        "aarch64" => Target::initialize_aarch64(&config),
        "x86_64" => Target::initialize_x86(&config),
        _ => unreachable!()
    }

    let triple = TargetMachine::normalize_triple(&TargetTriple::create(&target));
    let machine = Target::from_triple(&triple).unwrap().create_target_machine(&triple, "", "", OptimizationLevel::Default, RelocMode::Default, CodeModel::Default).unwrap();

    module.set_triple(&triple);
    module.set_data_layout(&machine.get_target_data().get_data_layout());

    module.verify().unwrap();
    println!("{}", module.print_to_string().to_string());

    create_dir_all("target").unwrap();
    machine.write_to_file(&module, FileType::Object, Path::new("target/main.obj")).unwrap();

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