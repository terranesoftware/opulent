mod generator;
mod lexer;
mod parser;

use std::{io::Result, path::PathBuf};

use clap::{Parser, Subcommand};

use crate::{generator::generate, lexer::lex, parser::parse};

#[derive(Parser)]
#[command(about = "the opulent toolchain", bin_name = "atelier", version)]
struct Atelier {
    #[command(subcommand)]
    command: Command
}

#[derive(Subcommand)]
enum Command {
    Build {
        path: PathBuf
    },
    Check {},
    Run {}
}

fn main() -> Result<()> {
    let cli = Atelier::parse();

    match cli.command {
        Command::Build { path } => {
            let tokens = lex(path)?;
            let constructs = parse(tokens);
            generate(constructs);

            Ok(())
        },
        Command::Check {  } => todo!(),
        Command::Run {  } => todo!()
    }
}