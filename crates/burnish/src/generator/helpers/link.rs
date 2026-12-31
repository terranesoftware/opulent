use std::{env::current_exe, process::Command};

pub(crate) fn link(os: &str) {
    let mut command = Command::new(current_exe().unwrap().with_file_name("lld"));
    let status = match os {
        "linux" => command.args([
            "-flavor", "gnu",
            "target/main.obj",
            "-e", "entry",
            "-o", "target/main"
        ]),
        "macos" => todo!("Linking for macos"),
        "windows" => command.args([
            "-flavor", "link",
            "target/main.obj",
            "/entry:entry",
            "/nodefaultlib",
            "/out:target/main.exe",
            "/subsystem:console"
        ]),
        _ => unreachable!()
    }.status().unwrap();
    assert!(status.success(), "Linking failed");
}