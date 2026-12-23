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
        version: Option<String>
    }
}

fn main() {
    let cli = Atelier::parse();

    match cli.command {
        AtelierCommand::Install { version } => {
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

            let status = Command::new("curl")
                .args([
                    &format!("https://github.com/terranesoftware/opulent/releases/download/burnish-{}/x86_64-linux", version),
                    "-fsSL",
                    "-o",
                    &format!("{}/.opulent/binaries/burnish", var("HOME").unwrap())
                ])
                .status()
                .unwrap();
            assert!(status.success())
        }
    }
}