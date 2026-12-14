use clap::Parser;

#[derive(Parser)]
struct Graphite {
    #[command(subcommand)]
    command: Command
}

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