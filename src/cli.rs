use clap::{Parser, Subcommand, ValueEnum};
use std::ffi::OsString;
use std::fmt;
use std::fmt::Formatter;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    version,
    about,
    after_help = "Any other command runs inside the app container:\n  ferry laravel migrate\n  ferry cargo add serde\n  ferry sh"
)]
pub struct Cli {
    /// Path to the application directory
    #[arg(short = 'C', long = "path", default_value = ".")]
    pub path: PathBuf,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Create a new project
    New {
        name: Option<String>,
        #[arg(short, long, value_enum)]
        db: Option<Database>,
    },
    /// Start existing project
    Up,
    /// Stop existing project
    Down {
        /// Also remove the volumes (the database data is lost)
        #[arg(short, long)]
        volumes: bool,
    },
    /// Relay a command to docker compose
    #[command(disable_help_flag = true)]
    Compose {
        /// Arguments passed to docker compose
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<OsString>,
    },
    /// Update ferry to the latest release
    SelfUpdate,
    /// Command relayed to app container
    #[command(external_subcommand)]
    External(Vec<OsString>),
}

#[derive(ValueEnum, Clone, Debug, PartialEq, Eq)]
#[value(rename_all = "lower")]
pub enum Database {
    Postgres,
    MySql,
    MariaDb,
}

impl Database {
    pub fn port(&self) -> u16 {
        match self {
            Database::Postgres => 5432,
            Database::MySql | Database::MariaDb => 3306,
        }
    }

    pub fn cargo_feature(&self) -> &'static str {
        match self {
            Database::Postgres => "database-postgres",
            Database::MySql | Database::MariaDb => "database-mysql",
        }
    }

    pub fn url(&self) -> String {
        format!(
            "{self}://{}:{}@db:{}/{}",
            crate::DB_USER,
            crate::DB_PASSWORD,
            self.port(),
            crate::DB_NAME
        )
    }
}

impl fmt::Display for Database {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            self.to_possible_value()
                .expect("case of Database enum should not be skipped")
                .get_name()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::error::ErrorKind;
    use std::assert_matches;

    fn parse_cli_args(args: &[&str]) -> Result<Cli, clap::Error> {
        let mut full_args: Vec<&str> = vec![env!("CARGO_PKG_NAME")];
        full_args.extend_from_slice(args);

        Cli::try_parse_from(full_args)
    }

    /// If panicked, print the clap error message that the user would see
    fn unwrap_or_panic(result: Result<Cli, clap::Error>) -> Cli {
        result.unwrap_or_else(|e: clap::Error| panic!("{e}"))
    }

    #[test]
    fn verify_cli() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }

    #[test]
    fn database_displays_its_cli_name() {
        assert_eq!(Database::Postgres.to_string(), "postgres");
        assert_eq!(Database::MySql.to_string(), "mysql");
        assert_eq!(Database::MariaDb.to_string(), "mariadb");
    }

    #[test]
    fn it_accepts_up() {
        let command: &str = "up";

        let cli: Cli = unwrap_or_panic(parse_cli_args(&[command]));

        assert_matches!(cli.command, Command::Up);
    }

    #[test]
    fn it_accepts_down() {
        let cli: Cli = unwrap_or_panic(parse_cli_args(&["down"]));

        assert_matches!(cli.command, Command::Down { volumes: false });
    }

    #[test]
    fn it_accepts_down_with_volumes_removal() {
        let cli: Cli = unwrap_or_panic(parse_cli_args(&["down", "-v"]));

        assert_matches!(cli.command, Command::Down { volumes: true });
    }

    #[test]
    fn it_accepts_self_update() {
        let cli: Cli = unwrap_or_panic(parse_cli_args(&["self-update"]));

        assert_matches!(cli.command, Command::SelfUpdate);
    }

    #[test]
    fn it_accepts_app_name_without_db_argument() {
        let app_name: &str = "demo";
        let command: &str = "new";

        let cli: Cli = unwrap_or_panic(parse_cli_args(&[command, app_name]));

        let Command::New { name, db } = cli.command else {
            panic!("expected {} got {:?}", command, cli.command)
        };

        assert_eq!(name, Some(app_name.to_string()));
        assert_eq!(db, None);
    }

    #[test]
    fn it_accepts_app_name_with_db_as_long_argument() {
        let app_name: &str = "demo";
        let command: &str = "new";

        let cli: Cli = unwrap_or_panic(parse_cli_args(&[command, app_name, "--db", "mariadb"]));

        let Command::New { name, db } = cli.command else {
            panic!("expected {} got {:?}", command, cli.command)
        };

        assert_eq!(name, Some(app_name.to_string()));
        assert_eq!(db, Some(Database::MariaDb));
    }

    #[test]
    fn it_accepts_app_name_with_db_as_short_argument() {
        let app_name: &str = "demo";
        let command: &str = "new";

        let cli: Cli = unwrap_or_panic(parse_cli_args(&[command, app_name, "-d", "mariadb"]));

        let Command::New { name, db } = cli.command else {
            panic!("expected {} got {:?}", command, cli.command)
        };

        assert_eq!(name, Some(app_name.to_string()));
        assert_eq!(db, Some(Database::MariaDb));
    }

    #[test]
    fn it_does_not_accept_with_unknown_args() {
        let Err(error) = parse_cli_args(&["new", "demo", "--database"]) else {
            panic!("should not accept --database argument")
        };

        assert_eq!(error.kind(), ErrorKind::UnknownArgument);
    }

    #[test]
    fn it_does_not_accept_with_invalid_value() {
        let Err(error) = parse_cli_args(&["new", "demo", "--db", "oracle"]) else {
            panic!("should not accept oracle value")
        };

        assert_eq!(error.kind(), ErrorKind::InvalidValue);
    }

    #[test]
    fn it_relays_unknown_subcommands_to_the_container() {
        let Ok(Cli {
            command: Command::External(args),
            ..
        }) = parse_cli_args(&["artisan", "migrate", "--force"])
        else {
            panic!("an unknown subcommand should be relayed to the container")
        };

        let expected: Vec<OsString> = ["artisan", "migrate", "--force"]
            .map(OsString::from)
            .to_vec();

        assert_eq!(args, expected);
    }

    #[test]
    fn it_keeps_options_after_the_subcommand_for_the_relayed_command() {
        let Ok(Cli {
            path,
            command: Command::External(args),
        }) = parse_cli_args(&["artisan", "-C", "foo"])
        else {
            panic!("an unknown subcommand should be relayed to the container")
        };

        let expected: Vec<OsString> = ["artisan", "-C", "foo"].map(OsString::from).to_vec();

        assert_eq!(args, expected);
        assert_eq!(path, PathBuf::from("."));
    }

    #[test]
    fn it_relays_compose_commands_with_their_options() {
        let Ok(Cli {
            command: Command::Compose { args },
            ..
        }) = parse_cli_args(&["compose", "logs", "-f"])
        else {
            panic!("a compose command should be relayed to docker")
        };

        let expected: Vec<OsString> = ["logs", "-f"].map(OsString::from).to_vec();

        assert_eq!(args, expected);
    }
}
