use std::path::Path;

pub(crate) fn path_is_dir(path: &Path) -> anyhow::Result<()> {
    if !path.is_dir() {
        return Err(anyhow::anyhow!(
            "Directory not found or not a directory: \"{}\"",
            path.display()
        ));
    }
    Ok(())
}

pub(crate) fn path_is_file(path: &Path) -> anyhow::Result<()> {
    if !path.is_file() {
        return Err(anyhow::anyhow!(
            "File not found or not a regular file: \"{}\"",
            path.display()
        ));
    }
    Ok(())
}

pub(crate) fn file_has_ext(path: &Path, expected_ext: &str) -> anyhow::Result<()> {
    path_is_file(path)?;
    path_has_ext(path, expected_ext)
}

pub(crate) fn path_has_ext(path: &Path, expected_ext: &str) -> anyhow::Result<()> {
    match path.extension() {
        Some(ext) if ext == expected_ext => Ok(()),
        Some(ext) => Err(anyhow::anyhow!(
            "Expected file with extension \"{expected_ext}\", found extension \"{ext:?}\", file \"{}\".",
            path.display()
        )),
        None => Err(anyhow::anyhow!(
            "Expected file with extension \"{expected_ext}\", no extension found for file \"{}\".",
            path.display()
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_output_can_be_new_but_input_must_exist() {
        let path = std::env::temp_dir().join(format!("shaypr-import-{}.rnote", std::process::id()));
        assert!(path_has_ext(&path, "rnote").is_ok());
        assert!(file_has_ext(&path, "rnote").is_err());
        assert!(path_has_ext(&path.with_extension("pdf"), "rnote").is_err());
    }
}
