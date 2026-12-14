use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(about = "the graphite toolchain", bin_name = "graphite", version)]
struct Graphite {
    #[command(subcommand)]
    command: Command
}

#[derive(Subcommand)]
enum Command {
    Build {},
    Check {},
    Run {}
}

fn main() {
    let cli = Graphite::parse();

    match cli.command {
        Command::Build {  } => todo!(),
        Command::Check {  } => todo!(),
        Command::Run {  } => todo!()
    }
}