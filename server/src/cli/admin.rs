use std::io::{self, IsTerminal};

use auth_service::admin;
use domain::email::Email;
use pico_args::Arguments;
use rtoolbox::print_tty::print_tty;
use snafu::{
    FromString, OptionExt, ResultExt, Whatever, ensure_whatever, whatever,
};

use crate::infra::config::Config;
use crate::infra::redis::Pool;

pub(crate) struct AdminCommand {
    action: Action,
    password_stdin: bool,
    yes: bool,
}

enum Action {
    Create {
        username: Option<String>,
        email: Option<String>,
    },
    ResetPassword {
        user_id: i32,
    },
}

impl AdminCommand {
    pub(super) fn parse(args: &mut Arguments) -> Result<Self, Whatever> {
        let action = match args
            .subcommand()
            .whatever_context("Invalid admin command")?
            .as_deref()
        {
            Some("create") => Action::Create {
                username: args
                    .opt_value_from_str("--username")
                    .whatever_context("Invalid username")?,
                email: args
                    .opt_value_from_str("--email")
                    .whatever_context("Invalid email")?,
            },
            Some("reset-password") => Action::ResetPassword {
                user_id: args
                    .value_from_str("--user-id")
                    .whatever_context("Expected --user-id <id>")?,
            },
            _ => {
                whatever!(
                    "Expected admin create or admin reset-password. Run thcdb-rs --help for usage."
                );
            }
        };
        let password_stdin = args.contains("--password-stdin");
        let yes = args.contains("--yes");
        if password_stdin {
            ensure_whatever!(yes, "--password-stdin requires --yes.");
            if let Action::Create { username, email } = &action {
                ensure_whatever!(
                    username.is_some() && email.is_some(),
                    "Supply --username and --email with --password-stdin."
                );
            }
        }
        Ok(Self {
            action,
            password_stdin,
            yes,
        })
    }

    pub(crate) async fn run(self) -> Result<(), Whatever> {
        if self.password_stdin {
            ensure_whatever!(
                !io::stdin().is_terminal(),
                "Redirect a file or pipe to --password-stdin."
            );
        } else {
            ensure_whatever!(
                io::stdin().is_terminal(),
                "Use a terminal or supply --password-stdin."
            );
        }

        let config =
            Config::load().whatever_context("Failed to load configuration")?;
        let database_url = config
            .get_string("database_url")
            .whatever_context("Missing DATABASE_URL")?;
        let db = infra_db::try_get_connection(&database_url).await.map_err(
            |_| {
                Whatever::without_source(
                    "Failed to connect to PostgreSQL".into(),
                )
            },
        )?;
        let admin_error =
            |err: admin::AdminError| Whatever::without_source(err.to_string());
        match self.action {
            Action::Create { username, email } => {
                let username = match username {
                    Some(username) => username,
                    None => prompt("Username: ")?,
                };
                let email = match email {
                    Some(email) => email,
                    None => prompt("Email: ")?,
                };
                let email = Email::parse(&email)
                    .whatever_context("Invalid email address")?;
                if !self.yes {
                    confirm(&format!(
                        "Have you verified that {username} controls {}?",
                        email.as_str()
                    ))?;
                }
                let password = read_password(self.password_stdin)?;
                let id = admin::create(&db, username, email, &password)
                    .await
                    .map_err(admin_error)?;
                println!("Created administrator with user ID {id}.");
            }
            Action::ResetPassword { user_id } => {
                let redis_url = config
                    .get_string("redis_url")
                    .whatever_context("Missing REDIS_URL")?;
                let user = admin::find_admin(&db, user_id)
                    .await
                    .map_err(admin_error)?;
                if !self.yes {
                    confirm(&format!(
                        "Reset the password for {} <{}> (user ID {user_id})?",
                        user.name, user.email
                    ))?;
                }
                let password = read_password(self.password_stdin)?;
                let redis =
                    Pool::connect(&redis_url, 1).await.map_err(|_| {
                        Whatever::without_source(
                            "Failed to connect to Redis".into(),
                        )
                    })?;
                admin::reset_password(&db, &redis.inner, &user, &password)
                    .await
                    .map_err(admin_error)?;
                println!("Administrator password reset.");
            }
        }
        Ok(())
    }
}

fn prompt(label: &str) -> Result<String, Whatever> {
    print_tty(label).whatever_context("Failed to display prompt")?;
    let mut line = String::new();
    io::stdin()
        .read_line(&mut line)
        .whatever_context("Failed to read input")?;
    Ok(line.trim().to_owned())
}

fn confirm(question: &str) -> Result<(), Whatever> {
    let answer = prompt(&format!("{question} [y/N] "))?;
    ensure_whatever!(
        answer.eq_ignore_ascii_case("y") || answer.eq_ignore_ascii_case("yes"),
        "Cancelled."
    );
    Ok(())
}

fn read_password(password_stdin: bool) -> Result<String, Whatever> {
    if password_stdin {
        return io::stdin()
            .lines()
            .next()
            .transpose()
            .whatever_context("Failed to read password from stdin")?
            .whatever_context("Expected a password on stdin");
    }
    let password = rpassword::prompt_password("New password: ")
        .whatever_context("Failed to read password")?;
    let confirmation = rpassword::prompt_password("Confirm password: ")
        .whatever_context("Failed to read password confirmation")?;
    ensure_whatever!(password == confirmation, "Passwords do not match.");
    Ok(password)
}
