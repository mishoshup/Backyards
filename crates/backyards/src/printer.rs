use std::ffi::OsString;
use std::io;
use std::io::IsTerminal as _;
use std::io::Write as _;

use anstyle::AnsiColor;
use anstyle::Effects;
use anstyle::Style;

const SUCCESS: Style = Style::new().fg_color(Some(anstyle::Color::Ansi(AnsiColor::Green)));
const ERROR: Style = Style::new()
    .fg_color(Some(anstyle::Color::Ansi(AnsiColor::Red)))
    .effects(Effects::BOLD);
const HINT: Style = Style::new().fg_color(Some(anstyle::Color::Ansi(AnsiColor::Cyan)));
const PATH: Style = Style::new().fg_color(Some(anstyle::Color::Ansi(AnsiColor::Cyan)));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Printer {
    is_json: bool,
    is_colour_enabled: bool,
}

impl Printer {
    pub(crate) fn detect(is_json: bool) -> Self {
        let no_colour = std::env::var_os("NO_COLOR");
        Self {
            is_json,
            is_colour_enabled: decide_colour(no_colour, io::stderr().is_terminal()),
        }
    }

    pub(crate) const fn is_json(self) -> bool {
        self.is_json
    }

    pub(crate) fn write_success(self, message: &str, path: &str) -> io::Result<()> {
        let line = format!(
            "{} {}",
            self.paint(SUCCESS, message),
            self.paint(PATH, path)
        );
        write_diagnostic(&line)
    }

    pub(crate) fn write_error(self, message: &str) -> io::Result<()> {
        let line = format!("{} {message}", self.paint(ERROR, "error:"));
        write_diagnostic(&line)
    }

    pub(crate) fn write_hint(self, message: &str) -> io::Result<()> {
        let line = format!("{} {message}", self.paint(HINT, "hint:"));
        write_diagnostic(&line)
    }

    fn paint(self, style: Style, text: &str) -> String {
        if self.is_colour_enabled {
            format!("{style}{text}{style:#}")
        } else {
            text.to_owned()
        }
    }
}

pub(crate) fn write_data(text: &str) -> io::Result<()> {
    writeln!(io::stdout().lock(), "{text}")
}

pub(crate) fn write_diagnostic(line: &str) -> io::Result<()> {
    writeln!(io::stderr().lock(), "{line}")
}

fn decide_colour(no_colour: Option<OsString>, is_terminal: bool) -> bool {
    let is_disabled = no_colour.is_some_and(|value| !value.is_empty());
    is_terminal && !is_disabled
}

#[cfg(test)]
mod tests {
    use super::decide_colour;

    #[test]
    fn colour_requires_a_terminal() {
        assert!(decide_colour(None, true));
        assert!(!decide_colour(None, false));
    }

    #[test]
    fn non_empty_no_colour_disables_colour() {
        assert!(!decide_colour(Some("1".into()), true));
        assert!(decide_colour(Some(String::new().into()), true));
    }
}
