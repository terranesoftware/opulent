mod lexer;

use std::{fs::read_to_string, io::Result, path::PathBuf};

use clap::{Parser, Subcommand};

use crate::lexer::lex;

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
            let file = read_to_string(path)?;
            lex(&file);

            Ok(())
        },
        Command::Check {  } => todo!(),
        Command::Run {  } => todo!()
    }
}