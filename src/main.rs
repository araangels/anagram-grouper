use std::env;
use std::fs;
use std::process::ExitCode;

use anagram_grouper::{group_words, render, split_words};

const USAGE: &str = "usage: anagram <wordlist> [--min-group N]";

#[derive(Debug, PartialEq, Eq)]
struct Options {
    path: String,
    min_group: usize,
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut path: Option<String> = None;
    let mut min_group = 2usize;
    let mut index = 0;

    while index < args.len() {
        let arg = &args[index];
        if arg == "--min-group" {
            index += 1;
            let raw = args
                .get(index)
                .ok_or_else(|| "--min-group needs a value".to_string())?;
            min_group = raw
                .parse::<usize>()
                .map_err(|_| format!("bad group size: {raw}"))?;
        } else if let Some(value) = arg.strip_prefix("--min-group=") {
            min_group = value
                .parse::<usize>()
                .map_err(|_| format!("bad group size: {value}"))?;
        } else if arg == "-h" || arg == "--help" {
            return Err(USAGE.to_string());
        } else if arg.starts_with('-') {
            return Err(format!("unknown flag: {arg}"));
        } else if path.is_none() {
            path = Some(arg.clone());
        } else {
            return Err("only one word list may be given".to_string());
        }
        index += 1;
    }

    let path = path.ok_or_else(|| USAGE.to_string())?;
    Ok(Options {
        path,
        min_group: min_group.max(1),
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let options = match parse_args(&args) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };

    let text = match fs::read_to_string(&options.path) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("cannot read {}: {error}", options.path);
            return ExitCode::from(1);
        }
    };

    let groups = group_words(split_words(&text), options.min_group);
    if groups.is_empty() {
        eprintln!(
            "no anagram classes with at least {} words",
            options.min_group
        );
        return ExitCode::SUCCESS;
    }

    print!("{}", render(&groups));
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_positional_path_and_flag() {
        let args = vec![
            "words.txt".to_string(),
            "--min-group".to_string(),
            "3".to_string(),
        ];
        assert_eq!(
            parse_args(&args),
            Ok(Options {
                path: "words.txt".to_string(),
                min_group: 3,
            })
        );
    }

    #[test]
    fn parses_inline_flag_form() {
        let args = vec!["words.txt".to_string(), "--min-group=4".to_string()];
        assert_eq!(parse_args(&args).unwrap().min_group, 4);
    }

    #[test]
    fn rejects_missing_path() {
        assert!(parse_args(&[]).is_err());
    }

    #[test]
    fn rejects_unknown_flag() {
        let args = vec!["--verbose".to_string()];
        assert!(parse_args(&args).is_err());
    }

    #[test]
    fn clamps_zero_group_size_to_one() {
        let args = vec!["words.txt".to_string(), "--min-group=0".to_string()];
        assert_eq!(parse_args(&args).unwrap().min_group, 1);
    }
}
