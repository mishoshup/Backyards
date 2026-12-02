#[macro_export]
macro_rules! formatting_toolchain {
    () => {
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../rustfmt-toolchain"))
    };
}

pub mod checks;
pub mod command;
pub mod report;
pub mod review;
pub mod workspace;
