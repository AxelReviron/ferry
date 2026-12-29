use crate::cli::Database;
use crate::filesystem;
use crate::filesystem::User;
use std::io;
use std::path::Path;

const VITE_HOST_SEARCH: &str = "host: 'localhost',";
const VITE_HOST_REPLACE: &str = "host: '0.0.0.0',\n        hmr: { host: 'localhost' },";
const ENV_DB_CONNECTION_SEARCH: &str = "DB_CONNECTION=postgres";
const ENV_DATABASE_URL_SEARCH: &str = "DATABASE_URL=postgres://postgres@127.0.0.1/laravel";
const CARGO_DB_FEATURE_SEARCH: &str = "database-postgres";
const DB_CONFIG_CONNECTION_SEARCH: &str = "\"postgres\",";
const DB_CONFIG_URL_SEARCH: &str = "\"postgres://postgres@127.0.0.1/laravel\"";

pub fn add_host_user_to_env(name: &str, user: &User) -> io::Result<()> {
    let env_path = Path::new(name).join(".env");
    let env_example_path = Path::new(name).join(".env.example");

    let uid = &user.uid;
    let gid = &user.gid;

    filesystem::append_to_file(&env_path, &format!("HOST_UID={uid}\nHOST_GID={gid}"))?;

    filesystem::append_to_file(
        &env_example_path,
        "# Your user and group ids (`id -u` and `id -g`)\nHOST_UID=\nHOST_GID=",
    )?;

    Ok(())
}

pub fn configure_database(name: &str, db: &Database) -> io::Result<()> {
    for file in [".env", ".env.example"] {
        let env_path = Path::new(name).join(file);

        filesystem::replace_file_content(
            &env_path,
            ENV_DB_CONNECTION_SEARCH,
            &format!("DB_CONNECTION={db}"),
        )?;
        filesystem::replace_file_content(
            &env_path,
            ENV_DATABASE_URL_SEARCH,
            &format!("DATABASE_URL={}", db.url()),
        )?;
    }

    let cargo_path = Path::new(name).join("Cargo.toml");

    filesystem::replace_file_content(&cargo_path, CARGO_DB_FEATURE_SEARCH, db.cargo_feature())?;

    let db_config_path = Path::new(name).join("src/config/database.rs");

    filesystem::replace_file_content(
        &db_config_path,
        DB_CONFIG_CONNECTION_SEARCH,
        &format!("\"{db}\","),
    )?;

    filesystem::replace_file_content(
        &db_config_path,
        DB_CONFIG_URL_SEARCH,
        &format!("\"{}\"", db.url()),
    )?;

    Ok(())
}

pub fn configure_vite(name: &str) -> io::Result<()> {
    let vite_config_path = Path::new(name).join("vite.config.ts");

    filesystem::replace_file_content(&vite_config_path, VITE_HOST_SEARCH, VITE_HOST_REPLACE)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::ValueEnum;
    use std::fs;
    use std::fs::create_dir_all;
    use tempfile::tempdir;

    fn copy_fixtures(destination: &Path, files: &[&str]) {
        let root_path = Path::new(env!("CARGO_MANIFEST_DIR"));

        for &file in files {
            let parent = Path::new(file)
                .parent()
                .expect("a fixture path should have a parent");

            create_dir_all(destination.join(parent)).unwrap_or_else(|e| {
                panic!("should be able to create the parent dir of {file}: {e}")
            });

            fs::copy(
                root_path.join("tests/fixtures/skeleton").join(file),
                destination.join(file),
            )
            .unwrap_or_else(|e| panic!("should be able to copy fixture {file}: {e}"));
        }
    }

    #[test]
    fn it_configures_vite_config() {
        let fixture: &str = "vite.config.ts";
        let tmp_dir = tempdir().expect("should be able to create temp dir");
        let tmp_dir_path = tmp_dir.path();
        let tmp_dir_name = tmp_dir_path
            .to_str()
            .expect("path should be a valid unicode");

        copy_fixtures(tmp_dir_path, &[fixture]);

        configure_vite(tmp_dir_name).expect("should be able to configure the fixture");

        let fixture_replaced = fs::read_to_string(tmp_dir_path.join(fixture))
            .unwrap_or_else(|_| panic!("should be able to read temp {fixture}"));

        insta::assert_snapshot!(format!("configured_{fixture}"), fixture_replaced);
    }

    #[test]
    fn it_configures_env_with_host_user_infos() {
        let fixtures: [&str; 2] = [".env", ".env.example"];
        let tmp_dir = tempdir().expect("should be able to create temp dir");
        let tmp_dir_path = tmp_dir.path();
        let tmp_dir_name = tmp_dir_path
            .to_str()
            .expect("path should be a valid unicode");

        let user = User {
            uid: "1000".to_string(),
            gid: "1000".to_string(),
        };

        copy_fixtures(tmp_dir_path, &fixtures);

        add_host_user_to_env(tmp_dir_name, &user)
            .expect("should be able to append values to fixture");

        for fixture in fixtures {
            let fixture_appended = fs::read_to_string(tmp_dir_path.join(fixture))
                .unwrap_or_else(|_| panic!("should be able to read temp {fixture}"));

            insta::assert_snapshot!(format!("host_user_{fixture}"), fixture_appended);
        }
    }

    #[test]
    fn it_configures_valid_db() {
        let fixtures_path: [&str; 4] = [
            "src/config/database.rs",
            ".env",
            ".env.example",
            "Cargo.toml",
        ];

        for db in Database::value_variants() {
            let tmp_dir = tempdir().expect("should be able to create temp dir");
            let tmp_dir_path = tmp_dir.path();

            for fixture in fixtures_path {
                copy_fixtures(tmp_dir_path, &[fixture]);
            }

            let tmp_dir_name = tmp_dir_path
                .to_str()
                .expect("path should be a valid unicode");

            configure_database(tmp_dir_name, db)
                .expect("should be able to replace fixtures values");

            for fixture in fixtures_path {
                let fixture_replaced = fs::read_to_string(tmp_dir_path.join(fixture))
                    .unwrap_or_else(|_| panic!("should be able to read temp {fixture}"));

                insta::assert_snapshot!(format!("{db}_{fixture}"), fixture_replaced);
            }
        }
    }
}
