#![forbid(unsafe_code)]

use std::env::consts::{ARCH, OS};
use std::io::{self, Write};

const HELP: &str = "\
Reports the version of canary and the system it was built for.

Usage: canary [--version | --help]
";

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Report,
    Version,
    Help,
}

impl Command {
    pub fn parse(arguments: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut arguments = arguments.into_iter();
        let command = match arguments.next().as_deref() {
            None => Self::Report,
            Some("--version") => Self::Version,
            Some("--help") => Self::Help,
            Some(other) => return Err(unexpected(other)),
        };
        arguments
            .next()
            .map_or(Ok(command), |extra| Err(unexpected(&extra)))
    }

    pub fn run(&self, out: &mut impl Write) -> io::Result<()> {
        let version = env!("CARGO_PKG_VERSION");
        match self {
            Self::Report => writeln!(out, "canary {version} {OS} {ARCH}"),
            Self::Version => writeln!(out, "canary {version}"),
            Self::Help => out.write_all(HELP.as_bytes()),
        }
    }
}

fn unexpected(argument: &str) -> String {
    format!("unexpected argument {argument:?}, see canary --help")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(arguments: &[&str]) -> Result<Command, String> {
        Command::parse(arguments.iter().map(ToString::to_string))
    }

    #[test]
    fn parses_every_command() {
        assert_eq!(parse(&[]), Ok(Command::Report));
        assert_eq!(parse(&["--version"]), Ok(Command::Version));
        assert_eq!(parse(&["--help"]), Ok(Command::Help));
    }

    #[test]
    fn refuses_what_it_does_not_know() {
        for arguments in [&["-x"][..], &["--version", "-x"]] {
            assert_eq!(
                parse(arguments),
                Err("unexpected argument \"-x\", see canary --help".to_owned())
            );
        }
    }

    #[test]
    fn reports_failed_output() {
        let mut full = [0_u8; 0];
        let error = Command::Report.run(&mut full.as_mut_slice()).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::WriteZero);
    }
}
