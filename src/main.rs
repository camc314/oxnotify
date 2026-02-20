#[cfg(not(target_os = "macos"))]
compile_error!("oxnotify currently supports macOS only.");

mod cli;
mod commands;
mod error;
mod output;

use clap::Parser;
use cli::{Cli, Commands};
use commands::{capabilities, dialog, info, send};
use error::CliError;
use output::{CommandOutput, OutputConfig};

fn main() {
    std::process::exit(run());
}

fn run() -> i32 {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(err) => {
            let _ = err.print();
            return 2;
        }
    };

    let config = OutputConfig {
        json: cli.json,
        quiet: cli.quiet,
    };

    let command_name = cli.command.as_str();

    let result: Result<CommandOutput, CliError> = match cli.command {
        Commands::Send(args) => send::run_send(&args).map(CommandOutput::Send),
        Commands::Dialog(args) => dialog::run_dialog(&args).map(CommandOutput::Dialog),
        Commands::Capabilities => Ok(CommandOutput::Capabilities(capabilities::get_capabilities())),
        Commands::Info => Ok(CommandOutput::Info(info::get_info())),
        Commands::Validate(args) => send::run_validate(&args).map(CommandOutput::Validate),
    };

    match result {
        Ok(output) => match output::print_success(&output, &config) {
            Ok(()) => 0,
            Err(err) => {
                let _ = output::print_error(command_name, &err, &config);
                err.exit_code()
            }
        },
        Err(err) => {
            let _ = output::print_error(command_name, &err, &config);
            err.exit_code()
        }
    }
}
