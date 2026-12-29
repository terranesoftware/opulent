use std::{env::current_exe, process::Command};

use inkwell::{builder::Builder, context::Context, module::Module};

use crate::resolver::Resolved;

// Function Body
pub(super) fn fb<'ctx>(
    builder: Builder<'ctx>,
    context: &'ctx Context,
    module: &Module<'ctx>,
    resolved: Vec<Resolved>,
    target: &str
) {
    todo!()
}

// Function Declaration
pub(super) fn fd<'ctx>(
    context: &'ctx Context,
    module: &Module<'ctx>,
    resolved: &Vec<Resolved>
) {
    todo!()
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