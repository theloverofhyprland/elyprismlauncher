// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/Commandline.cpp` (`Commandline::splitArgs`).

/// Mirrors `QStringList Commandline::splitArgs(QString args)`.
///
/// Splits on unquoted spaces; honors `'` and `"` quoting; `\` escapes the
/// next character (including inside quotes).
pub fn split_args(args: &str) -> Vec<String> {
    let mut argv: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut escape = false;
    let mut inquotes: Option<char> = None;

    for cchar in args.chars() {
        if escape {
            // \ escaped
            current.push(cchar);
            escape = false;
        } else if let Some(q) = inquotes {
            // in "quotes"
            if cchar == '\\' {
                escape = true;
            } else if cchar == q {
                inquotes = None;
            } else {
                current.push(cchar);
            }
        } else if cchar == ' ' {
            // otherwise
            if !current.is_empty() {
                argv.push(std::mem::take(&mut current));
            }
        } else if cchar == '"' || cchar == '\'' {
            inquotes = Some(cchar);
        } else {
            current.push(cchar);
        }
    }
    if !current.is_empty() {
        argv.push(current);
    }
    argv
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_split() {
        assert_eq!(split_args("a b c"), vec!["a", "b", "c"]);
    }

    #[test]
    fn quoted_spaces_stay_together() {
        // C++ quirk: a single `\` inside quotes escapes and is CONSUMED,
        // so "C:\Program Files\jvm" yields `C:Program Filesjvm`.
        assert_eq!(
            split_args("java \"C:\\Program Files\\jvm\" -x"),
            vec!["java", "C:Program Filesjvm", "-x"]
        );
        // Doubled backslashes survive, as in the C++ splitter.
        assert_eq!(
            split_args("java \"C:\\\\Program Files\\\\jvm\" -x"),
            vec!["java", "C:\\Program Files\\jvm", "-x"]
        );
    }

    #[test]
    fn escaped_quote_inside_quotes() {
        assert_eq!(split_args("\"a \\\"quoted\\\" b\""), vec!["a \"quoted\" b"]);
    }

    #[test]
    fn single_quotes_work() {
        assert_eq!(split_args("'a b' c"), vec!["a b", "c"]);
    }

    #[test]
    fn multiple_spaces_collapse() {
        assert_eq!(split_args("  a   b  "), vec!["a", "b"]);
    }
}
