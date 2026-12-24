#![forbid(unsafe_code)]

use std::io::{self, Write};
use std::process::ExitCode;

use canary::Command;

fn main() -> ExitCode {
    let arguments = std::env::args_os()
        .skip(1)
        .map(|argument| argument.to_string_lossy().into_owned());
    let command = match Command::parse(arguments) {
        Ok(command) => command,
        Err(message) => {
            _ = writeln!(io::stderr(), "canary: {message}");
            return ExitCode::from(2);
        }
    };
    match command.run(&mut io::stdout().lock()) {
        Err(error) if error.kind() != io::ErrorKind::BrokenPipe => {
            _ = writeln!(io::stderr(), "canary: {error}");
            ExitCode::FAILURE
        }
        _ => ExitCode::SUCCESS,
    }
}
