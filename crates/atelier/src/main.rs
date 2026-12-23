use std::{env::var, process::Command};

use clap::{Parser, Subcommand};
use toml::{Table, from_str};

#[derive(Parser)]
#[command(about = "opulent's toolchain manager", bin_name = "atelier", version)]
struct Atelier {
    #[command(subcommand)]
    command: AtelierCommand
}

#[derive(Subcommand)]
enum AtelierCommand {
    Install {
        #[arg(long, short)]
        default: bool,
        
        #[arg(long, short)]
        version: Option<String>
    }
}

fn main() {
    let cli = Atelier::parse();

    match cli.command {
        AtelierCommand::Install { default, version } => {
            let version = match version {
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
            }
        }
    }
}