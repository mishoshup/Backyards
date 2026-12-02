mod error;
mod finding;
mod line_scan;

pub use error::GateError;
pub use finding::Finding;
pub use finding::Severity;
pub use finding::count_errors;
pub(crate) use finding::pluralize;
pub(crate) use finding::report_findings;
pub use finding::write_report_line;
pub(crate) use line_scan::ScanRule;
pub(crate) use line_scan::describe_matches;
pub(crate) use line_scan::report_matching_lines;
