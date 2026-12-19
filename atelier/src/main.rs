mod generator;
mod lexer;
mod parser;

use std::{env::set_current_dir, io::Result, path::{Path, PathBuf}};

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
        #[arg(long, short)]
        path: Option<PathBuf>
    },
    Check {},
    Run {}
}

fn main() -> Result<()> {
    let cli = Atelier::parse();

    match cli.command {
        Command::Build { path } => {
            if let Some(path) = path {
                set_current_dir(path)?;
            }

            let tokens = lex(Path::new("source/main.op").to_path_buf())?;
            let constructs = parse(tokens);
            generate(constructs);

            Ok(())
        },
        Command::Check {  } => todo!(),
        Command::Run {  } => todo!()
    }
}