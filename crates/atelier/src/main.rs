use std::{env::{current_dir, set_current_dir}, fs::{File, create_dir, write}, path::PathBuf, process::{Command, exit}};

use burnish::{Error, burnish};
use clap::{ArgGroup, Parser, Subcommand};

const TARGETS: [&str; 5] = [
    "aarch64-linux",
    "aarch64-macos",
    "aarch64-windows",
    "x86_64-linux",
    "x86_64-windows"
];

#[derive(Parser)]
#[command(about = "the opulent toolchain", bin_name = "atelier", version)]
struct Atelier {
    #[command(subcommand)]
    command: AtelierCommand
}

#[derive(Subcommand)]
enum AtelierCommand {
    Build {
        #[arg(long, short)]
        path: Option<PathBuf>,
        
        #[arg(long, short, value_parser = TARGETS)]
        target: String
    },
    Check {},
    #[command(group(ArgGroup::new("kind").args(["binary", "library"]).required(true)))]
    New {
        #[arg(long, short)]
        binary: bool,
        
        #[arg(long, short)]
        library: bool,
        
        name: Option<String>,
    },
    Run {
        #[arg(long, short)]
        path: Option<PathBuf>,
        
        #[arg(long, short, value_parser = TARGETS)]
        target: String
    },
    Upgrade {}
}

fn main() -> Result<(), Error> {
    let cli = Atelier::parse();

    match cli.command {
        AtelierCommand::Build { path, target } => burnish(path, target.as_str()),
        AtelierCommand::Check {  } => todo!(),
        AtelierCommand::New { binary, library, name } => {
            if let Some(name) = name {
                create_dir(&name)?;
                set_current_dir(name)?;
            }
            
            let path = current_dir()?;
            let name = path.file_name().unwrap().to_str().unwrap();
            create_dir("source")?;
            let r#type = if binary {
                write("source/main.op", "function main() {\n    \n}")?;

                "binary"
            }
            else if library {
                // I don't know if I like "root" as a name,
                // could get it to fit more in with "chalice", but main would have to adjust then too
                File::create("source/root.op")?;

                "library"
            }
            else {
                unreachable!();
            };
            write("chalice.toml", format!("name = \"{}\"\ntype = \"{}\"\nversion = \"0.1.0\"\n\n[dependencies]\n", name, r#type))?;
            
            Ok(())
        },
        AtelierCommand::Run { path, target } => {
            burnish(path, target.as_str())?;
            
            let status = Command::new("target/main").status()?;
            exit(status.code().unwrap_or(1));
        },
        AtelierCommand::Upgrade { } => {
            todo!()
            
            /* let version = match version {
                Some(version) => version,
                None => {
                    let output = Command::new("curl")
                        .args([
                            "https://raw.githubusercontent.com/terranesoftware/opulent/main/versions.toml",
                            "-fsSL"
                        ])
                        .output()
                        .unwrap();
                    assert!(output.status.success());
                    
                    let file: Table = from_str(&String::from_utf8(output.stdout).unwrap()).unwrap();
                    
                    file.get("burnish").unwrap().as_str().unwrap().to_string()
                }
            };

            let toolchain = format!("{}/.opulent/toolchains/{}/burnish", var("HOME").unwrap(), version);
            let status = Command::new("curl")
                .args([
                    &format!("https://github.com/terranesoftware/opulent/releases/download/burnish-{}/x86_64-linux", version),
                    "--create-dirs",
                    "-fsSL",
                    "-o",
                    &toolchain
                ])
                .status()
                .unwrap();
            assert!(status.success());

            let status = Command::new("chmod")
                .args([
                    "+x",
                    &toolchain
                ])
                .status()
                .unwrap();
            assert!(status.success());

            if default {
                #[cfg(unix)]
                {
                    use std::{fs::rename, os::unix::fs::symlink, path::PathBuf};

                    let link = PathBuf::from(format!("{}/.opulent/binaries/burnish", var("HOME").unwrap()));
                    let temporary = link.with_extension(".tmp");
                    symlink(toolchain, &temporary).unwrap();
                    rename(temporary, link).unwrap();
                }

                #[cfg(windows)]
                todo!()
            } */
        }
    }
}