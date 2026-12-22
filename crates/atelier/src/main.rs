use clap::{Parser, Subcommand};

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
        AtelierCommand::Install { version } => ()
    }
}