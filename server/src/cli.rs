mod admin;

use std::path::PathBuf;

use pico_args::Arguments;
use snafu::{ResultExt, Whatever, whatever};

use self::admin::AdminCommand;

pub(crate) const USAGE: &str = "\
Usage:
  thcdb-rs
  thcdb-rs --openapi <path>
  thcdb-rs admin create [--username <name>] [--email <address>] [--yes] [--password-stdin]
  thcdb-rs admin reset-password --user-id <id> [--yes] [--password-stdin]

  --yes             Skip confirmation. For create, this confirms email ownership.
  --password-stdin  Read one line from stdin. Requires --yes and all account details.";

pub(crate) enum CliArgs {
    Serve,
    OpenApi(PathBuf),
    Admin(AdminCommand),
    Help,
}

impl CliArgs {
    pub(crate) fn parse() -> Result<Self, Whatever> {
        let mut args = Arguments::from_env();
        if args.contains(["-h", "--help"]) {
            return Ok(Self::Help);
        }

        let command = match args
            .subcommand()
            .whatever_context("Invalid command")?
            .as_deref()
        {
            Some("admin") => Self::Admin(AdminCommand::parse(&mut args)?),
            Some(_) => {
                whatever!("Unknown command. Run thcdb-rs --help for usage.");
            }
            None => args
                .opt_value_from_os_str("--openapi", |x| {
                    Ok::<_, &str>(PathBuf::from(x))
                })
                .whatever_context("Failed to parse OpenAPI output path")?
                .map_or(Self::Serve, Self::OpenApi),
        };

        if !args.finish().is_empty() {
            whatever!("Unexpected argument. Run thcdb-rs --help for usage.");
        }
        Ok(command)
    }
}
