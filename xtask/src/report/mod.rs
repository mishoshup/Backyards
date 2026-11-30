mod error;
mod finding;
mod line_scan;

pub use error::GateError;
pub use finding::Finding;
pub use finding::Severity;
pub use finding::count_errors;
pub use finding::pluralize;
pub use finding::report_findings;
pub use finding::write_report_line;
pub use line_scan::ScanRule;
pub use line_scan::describe_matches;
pub use line_scan::report_matching_lines;
