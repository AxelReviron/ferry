use crate::helper::fail;
use std::fs::{Metadata, OpenOptions};
use std::io::Write;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::{env, fs};

pub struct User {
    pub uid: String,
    pub gid: String,
}

pub fn get_user() -> User {
    let current_dir: PathBuf = get_current_dir();
    let current_dir_meta: Metadata = get_current_dir_metadata(&current_dir);
    let uid = current_dir_meta.uid();
    let gid = current_dir_meta.gid();

    User {
        uid: format!("{uid}"),
        gid: format!("{gid}"),
    }
}

pub fn get_current_dir() -> PathBuf {
    env::current_dir()
        .unwrap_or_else(|e| fail(&format!("Could not get current directory path: {e}")))
}

pub fn append_to_file(path: &Path, content: &str) -> std::io::Result<()> {
    let mut file = OpenOptions::new().append(true).open(path)?;
    writeln!(file)?;
    writeln!(file, "{content}")?;

    Ok(())
}

pub fn replace_file_content(path: &Path, search: &str, replace: &str) -> std::io::Result<()> {
    let content = fs::read_to_string(path)?;

    if content.matches(search).count() != 1 {
        return Err(std::io::Error::other(format!(
            "expected exactly one `{search}` in {}",
            path.display()
        )));
    }

    fs::write(path, content.replace(search, replace))?;

    Ok(())
}

fn get_current_dir_metadata(current_dir: &Path) -> Metadata {
    fs::metadata(current_dir)
        .unwrap_or_else(|e| fail(&format!("Could not get current dir metadata: {e}")))
}
