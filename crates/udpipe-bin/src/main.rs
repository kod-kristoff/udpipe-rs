use clap::Parser;

use crate::cli::flags;

mod cli;

fn main() -> anyhow::Result<()> {
    let args = flags::Options::parse();
    match args.command {
        flags::Command::Run(cmd) => cmd.run(),
        flags::Command::Train(cmd) => cmd.run(),
        flags::Command::Detokenize(cmd) => cmd.run(),
    }
}
