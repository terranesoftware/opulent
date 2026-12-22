mod error;
use error::Error;

mod generator;
use generator::generate;

mod helpers;
use helpers::build;

mod lexer;
use lexer::lex;

mod parser;
use parser::parse;

use std::{env::{current_dir, set_current_dir}, fs::{File, create_dir, write}, path::PathBuf, process::{Command, exit}};

use clap::{ArgGroup, Parser, Subcommand};

const TARGETS: [&str; 5] = [
    "aarch64-linux",
    "aarch64-macos",
    "aarch64-windows",
    "x86_64-linux",
    "x86_64-windows"
];

#[derive(Parser)]
#[command(about = "opulent's chalice manager", bin_name = "burnish", version)]
struct Burnish {
    #[command(subcommand)]
    command: BurnishCommand
}

#[derive(Subcommand)]
enum BurnishCommand {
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
    }
}

fn main() -> Result<(), Error> {
    let cli = Burnish::parse();

    match cli.command {
        BurnishCommand::Build { path, target } => build(path, target.as_str()),
        BurnishCommand::Check {  } => todo!(),
        BurnishCommand::New { binary, library, name } => {
            if let Some(name) = name {
                create_dir(&name)?;
                set_current_dir(name)?;
            }

            let path = current_dir()?;
            let name = path.file_name().unwrap().to_str().unwrap();
            create_dir("source")?;
            if binary {
                write("source/main.op", "function main() {\n    \n}")?;
            }
            else if library {
                // I don't know if I like "root" as a name,
                // could get it to fit more in with "chalice", but main would have to adjust then too
                File::create("source/root.op")?;
            }
            write("chalice.toml", format!("name = \"{}\"\nversion = \"0.1.0\"\n\n[dependencies]\n", name))?;

            Ok(())
        },
        BurnishCommand::Run { path, target } => {
            build(path, target.as_str())?;
            
            let status = Command::new("target/main").status()?;
            exit(status.code().unwrap_or(1));
        }
    }
}