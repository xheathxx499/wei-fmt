use std::env;
use std::process::ExitCode;

use wei_fmt::{format_wei, parse_wei};

const USAGE: &str = "usage: weifmt <wei>\n\nConvert a base-10 wei amount to an exact decimal ether string.";

enum Command {
    Help,
    Format(String),
}

fn parse_cli(args: impl IntoIterator<Item = String>) -> Result<Command, &'static str> {
    let mut args = args.into_iter();
    let Some(first) = args.next() else {
        return Err("missing wei amount");
    };

    if first == "-h" || first == "--help" {
        return Ok(Command::Help);
    }

    if args.next().is_some() {
        return Err("expected exactly one wei amount");
    }

    Ok(Command::Format(first))
}

fn main() -> ExitCode {
    match parse_cli(env::args().skip(1)) {
        Ok(Command::Help) => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(Command::Format(input)) => match parse_wei(&input) {
            Ok(value) => {
                println!("{}", format_wei(value));
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::from(1)
            }
        },
        Err(message) => {
            eprintln!("{message}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}
