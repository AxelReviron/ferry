use std::fs::{Metadata, OpenOptions};
use std::io::Write;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

pub struct User {
    pub uid: String,
    pub gid: String,
}

pub fn get_user() -> io::Result<User> {
    let current_dir: PathBuf = get_current_dir()?;
    let current_dir_meta: Metadata = get_current_dir_metadata(&current_dir)?;
    let uid = current_dir_meta.uid();
    let gid = current_dir_meta.gid();

    Ok(User {
        uid: format!("{uid}"),
        gid: format!("{gid}"),
    })
}

pub fn get_current_dir() -> io::Result<PathBuf> {
    env::current_dir()
        .map_err(|e| io::Error::other(format!("Could not get current directory path: {e}")))
}

pub fn append_to_file(path: &Path, content: &str) -> io::Result<()> {
    let mut file = OpenOptions::new().append(true).open(path)?;
    writeln!(file)?;
    writeln!(file, "{content}")?;

    Ok(())
}

pub fn replace_file_content(path: &Path, search: &str, replace: &str) -> io::Result<()> {
    let content = fs::read_to_string(path)?;

    if content.matches(search).count() != 1 {
        return Err(io::Error::other(format!(
            "expected exactly one `{search}` in {}",
            path.display()
        )));
    }

    fs::write(path, content.replace(search, replace))?;

    Ok(())
}

fn get_current_dir_metadata(current_dir: &Path) -> io::Result<Metadata> {
    fs::metadata(current_dir)
        .map_err(|e| io::Error::other(format!("Could not get current dir metadata: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn fails_to_replace_when_search_is_not_found() {
        let tmp_dir = tempdir().expect("should be able to create temp dir");
        let file_path = tmp_dir.path().join("crab");
        let original_content = "Carcinization is underway";

        fs::write(&file_path, original_content).expect("should be able to write to tmp file");

        let result = replace_file_content(
            &file_path,
            "Carcinization is not real",
            "Everything is a crab",
        );

        assert!(result.is_err());
        assert_eq!(
            fs::read_to_string(&file_path).expect("should be able to read tmp file"),
            original_content,
            "the file should not be modified when the search is not found"
        );
    }

    #[test]
    fn fails_to_replace_when_search_is_found_twice() {
        let tmp_dir = tempdir().expect("should be able to create temp dir");
        let file_path = tmp_dir.path().join("crab");
        let original_content = "Carcinization is underway\nCarcinization is underway";

        fs::write(&file_path, original_content).expect("should be able to write to tmp file");

        let result = replace_file_content(
            &file_path,
            "Carcinization is underway",
            "Everything is a crab",
        );

        assert!(result.is_err());
        assert_eq!(
            fs::read_to_string(&file_path).expect("should be able to read tmp file"),
            original_content,
            "the file should not be modified when the search is found more than once"
        );
    }

    #[test]
    fn fails_to_replace_when_file_is_not_found() {
        let tmp_dir = tempdir().expect("should be able to create temp dir");
        let fake_file_path = tmp_dir.path().join("crab");

        let result = replace_file_content(
            &fake_file_path,
            "Carcinization is not real",
            "Everything is a crab",
        );

        assert!(result.is_err());
    }

    #[test]
    fn it_appends_to_file() {
        let tmp_dir = tempdir().expect("should be able to create temp dir");
        let file_path = tmp_dir.path().join("crab");
        let original_content = "Carcinization is underway";
        let additional_content = "Everything is a crab";

        fs::write(&file_path, original_content).expect("should be able to write to tmp file");

        let result = append_to_file(&file_path, additional_content);

        assert!(result.is_ok());
        assert_eq!(
            fs::read_to_string(&file_path).expect("should be able to read tmp file"),
            format!("{original_content}\n{additional_content}\n"),
            "the additional content should be appended to the file"
        );
    }

    #[test]
    fn fails_to_append_when_file_is_not_found() {
        let tmp_dir = tempdir().expect("should be able to create temp dir");
        let file_path = tmp_dir.path().join("crab");
        let additional_content = "Everything is a crab";

        let result = append_to_file(&file_path, additional_content);

        assert!(result.is_err());
        assert!(
            !file_path.exists(),
            "the file should not be created when it does not exist"
        );
    }
}
