use std::{fs, path::Path};

use anyhow::{Context, Result, anyhow};
use rayon::prelude::*;

pub fn directory_size(path: &Path) -> Result<u64> {
    let entries = fs::read_dir(path)
        .with_context(|| format!("failed to read {}", path.display()))?
        .collect::<std::io::Result<Vec<_>>>()
        .with_context(|| format!("failed to enumerate {}", path.display()))?;

    entries
        .into_par_iter()
        .map(|entry| {
            let path = entry.path();
            let metadata = fs::symlink_metadata(&path)
                .with_context(|| format!("failed to inspect {}", path.display()))?;
            if metadata.is_dir() {
                directory_size(&path)
            } else {
                Ok(metadata.len())
            }
        })
        .try_reduce(
            || 0,
            |left, right| {
                left.checked_add(right)
                    .ok_or_else(|| anyhow!("worktree size exceeds u64"))
            },
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_nested_files() {
        let directory = tempfile::tempdir().expect("temporary directory should be created");
        let nested = directory.path().join("nested");
        fs::create_dir(&nested).expect("nested directory should be created");
        fs::write(directory.path().join("a"), b"abc").expect("first file should be written");
        fs::write(nested.join("b"), b"12345").expect("second file should be written");

        assert_eq!(
            directory_size(directory.path()).expect("size should calculate"),
            8
        );
    }
}
