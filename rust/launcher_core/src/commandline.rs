// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Port of `Commandline::splitArgs` from `launcher/Commandline.h/cpp`.
//! Splits a string into argv items like a shell would do.

/// Split a command line string into arguments. Mirrors `Commandline::splitArgs`.
pub fn split_args(args: &str) -> Vec<String> {
    let mut argv = Vec::new();
    let mut current = String::new();
    let mut escape = false;
    let mut in_quotes: Option<char> = None;

    for c in args.chars() {
        if escape {
            current.push(c);
            escape = false;
        } else if let Some(quote_char) = in_quotes {
            if c == '\\' {
                escape = true;
            } else if c == quote_char {
                in_quotes = None;
            } else {
                current.push(c);
            }
        } else {
            match c {
                ' ' => {
                    if !current.is_empty() {
                        argv.push(current);
                        current = String::new();
                    }
                }
                '"' | '\'' => {
                    in_quotes = Some(c);
                }
                _ => {
                    current.push(c);
                }
            }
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
    fn test_simple() {
        assert_eq!(split_args("a b c"), vec!["a", "b", "c"]);
    }

    #[test]
    fn test_quoted() {
        assert_eq!(split_args(r#""hello world" test"#), vec!["hello world", "test"]);
        assert_eq!(split_args("'hello world' test"), vec!["hello world", "test"]);
    }

    #[test]
    fn test_escaped() {
        assert_eq!(split_args(r#"hello\"world"#), vec![r#"hello"world"#]);
        assert_eq!(split_args(r#"'hello\'world'"#), vec!["hello'world"]);
    }

    #[test]
    fn test_mixed() {
        assert_eq!(split_args(r#"arg1 "arg 2" 'arg 3' arg4"#), vec!["arg1", "arg 2", "arg 3", "arg4"]);
    }

    #[test]
    fn test_empty() {
        assert_eq!(split_args(""), Vec::<String>::new());
        assert_eq!(split_args("   "), Vec::<String>::new());
    }
}