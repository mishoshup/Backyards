use std::io::Write as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;
use std::path::PathBuf;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use crate::report::GateError;
use crate::review::ReviewerMode;
use crate::review::removal::report_removal_result;

const PROMPT_FILE_MODE: u32 = 0o600;
static NEXT_SEQUENCE: AtomicUsize = AtomicUsize::new(0);

pub(crate) struct PromptFile {
    path: PathBuf,
    is_removed: bool,
}

impl PromptFile {
    pub(crate) fn create(mode: ReviewerMode, content: &str) -> Result<Self, GateError> {
        let path = build_unique_path(mode);
        write_private_file(&path, content).map_err(|source| GateError::WriteFile {
            path: path.clone(),
            source,
        })?;
        Ok(Self {
            path,
            is_removed: false,
        })
    }

    #[must_use]
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn remove(mut self) -> Result<(), GateError> {
        std::fs::remove_file(&self.path).map_err(|source| GateError::RemoveFile {
            path: self.path.clone(),
            source,
        })?;
        self.is_removed = true;
        Ok(())
    }
}

impl Drop for PromptFile {
    fn drop(&mut self) {
        if !self.is_removed {
            report_removal_failure(&self.path);
        }
    }
}

fn report_removal_failure(path: &Path) {
    report_removal_result(path, std::fs::remove_file(path));
}

fn build_unique_path(mode: ReviewerMode) -> PathBuf {
    build_unique_temporary_path(&format!("backyards-review-{}", mode.label()), ".prompt")
}

pub(crate) fn build_unique_temporary_path(prefix: &str, suffix: &str) -> PathBuf {
    let nanoseconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    std::env::temp_dir().join(format!(
        "{prefix}-{}-{nanoseconds}-{}{suffix}",
        std::process::id(),
        NEXT_SEQUENCE.fetch_add(1, Ordering::SeqCst)
    ))
}

pub(crate) fn write_private_file(path: &Path, content: &str) -> std::io::Result<()> {
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(PROMPT_FILE_MODE)
        .open(path)?;
    file.write_all(content.as_bytes()).inspect_err(|_| {
        report_removal_failure(path);
    })
}
