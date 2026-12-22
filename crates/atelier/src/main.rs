use std::io::Result;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(about = "opulent's toolchain manager", bin_name = "atelier", version)]
struct Atelier {
    #[command(subcommand)]
    command: AtelierCommand
}

#[derive(Subcommand)]
enum AtelierCommand {
    
}

fn main() -> Result<()> {
    let cli = Atelier::parse();

    match cli.command {
        
    }
}