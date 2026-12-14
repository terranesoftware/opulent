mod lexer;
mod parser;

use std::{io::Result, path::PathBuf};

use clap::{Parser, Subcommand};

use crate::{lexer::lex, parser::parse};

#[derive(Parser)]
#[command(about = "the graphite toolchain", bin_name = "graphite", version)]
struct Graphite {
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
    let cli = Graphite::parse();

    match cli.command {
        Command::Build { path } => {
            let tokens = lex(path)?;
            let constructs = parse(tokens);
            println!("{:#?}", constructs);

            Ok(())
        },
        Command::Check {  } => todo!(),
        Command::Run {  } => todo!()
    }
}