use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

use xtask::report::Finding;
use xtask::report::Severity;
use xtask::workspace::Repository;

static FIXTURE_COUNTER: AtomicUsize = AtomicUsize::new(0);

pub(crate) const CLEAN_MANIFEST: &str = "[package]\nname = \"x\"\n\n[lints]\nworkspace = true\n";

pub(crate) struct Fixture {
    root: PathBuf,
}

impl Fixture {
    pub(crate) fn create() -> Self {
        let number = FIXTURE_COUNTER.fetch_add(1, Ordering::SeqCst);
        let root =
            std::env::temp_dir().join(format!("xtask-fixture-{}-{number}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let fixture = Self { root };
        fixture.initialize_git();
        fixture
    }

    fn initialize_git(&self) {
        let status = Command::new("git")
            .args(["init", "--quiet"])
            .current_dir(&self.root)
            .status()
            .unwrap();
        assert!(status.success());
    }

    pub(crate) fn write(&self, relative: &str, content: &str) {
        let path = self.root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    pub(crate) fn path(&self) -> &std::path::Path {
        &self.root
    }

    pub(crate) fn repository(&self) -> Repository {
        Repository::rooted_at(self.root.clone())
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.root).unwrap();
    }
}

pub(crate) fn error_messages(findings: &[Finding]) -> Vec<String> {
    findings
        .iter()
        .filter(|finding| finding.severity == Severity::Error)
        .map(|finding| finding.message.clone())
        .collect()
}

pub(crate) fn warning_messages(findings: &[Finding]) -> Vec<String> {
    findings
        .iter()
        .filter(|finding| finding.severity == Severity::Warning)
        .map(|finding| finding.message.clone())
        .collect()
}

pub(crate) fn any_message_contains(findings: &[Finding], needle: &str) -> bool {
    findings
        .iter()
        .any(|finding| finding.message.contains(needle))
}
