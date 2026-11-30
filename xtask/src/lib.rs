#[macro_export]
macro_rules! formatting_toolchain {
    () => {
        "nightly-2026-05-20"
    };
}

pub mod checks;
pub mod command;
pub mod report;
pub mod review;
pub mod workspace;
