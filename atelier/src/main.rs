mod generator;
mod helpers;
mod lexer;
mod parser;

use std::{io::Result, path::PathBuf, process::{Command, exit}};

use clap::{Parser, Subcommand};

use crate::{generator::generate, helpers::build, lexer::lex, parser::parse};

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
        path: Option<PathBuf>
    },
    Check {},
    Run {
        #[arg(long, short)]
        path: Option<PathBuf>
    }
}

fn main() -> Result<()> {
    let cli = Atelier::parse();

    match cli.command {
        AtelierCommand::Build { path } => build(path),
        AtelierCommand::Check {  } => todo!(),
        AtelierCommand::Run { path } => {
            build(path)?;
            
            let status = Command::new("target/main").status()?;
            exit(status.code().unwrap_or(1));
        }
    }
}