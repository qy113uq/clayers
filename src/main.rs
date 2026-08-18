//! Command line front end for the clayers config merger.

use clayers::merge::{merge_layers, Merged};
use clayers::parse::{parse_document, Layer};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "\
clayers - merge layered key-value configuration

usage:
    clayers <base.conf> [override.conf ...] [--explain] [--json]

options:
    --explain   show the file each winning key came from
    --json      print the effective map as JSON
    -h, --help  show this message
";

#[derive(Debug, Default)]
struct Options {
    files: Vec<PathBuf>,
    explain: bool,
    json: bool,
}

fn parse_args(args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut options = Options::default();
    for arg in args {
        match arg.as_str() {
            "--explain" => options.explain = true,
            "--json" => options.json = true,
            "-h" | "--help" => return Err(String::new()),
            other if other.starts_with('-') => return Err(format!("unknown flag `{other}`")),
            other => options.files.push(PathBuf::from(other)),
        }
    }
    if options.files.is_empty() {
        return Err(String::from("no input files given"));
    }
    Ok(options)
}

fn load(name: &PathBuf) -> Result<(String, Layer), String> {
    let text = fs::read_to_string(name).map_err(|err| format!("{}: {err}", name.display()))?;
    let layer = parse_document(&text).map_err(|err| format!("{}: {err}", name.display()))?;
    Ok((name.display().to_string(), layer))
}

fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            other => out.push(other),
        }
    }
    out
}

fn render(merged: &Merged, options: &Options) -> String {
    let mut out = String::new();
    if options.json {
        out.push_str("{\n");
        let total = merged.len();
        for (index, (key, entry)) in merged.iter().enumerate() {
            out.push_str(&format!("  \"{}\": \"{}\"", escape(key), escape(&entry.value)));
            if index + 1 < total {
                out.push(',');
            }
            out.push('\n');
        }
        out.push_str("}\n");
    } else if options.explain {
        for (key, entry) in merged.iter() {
            out.push_str(&format!("{key} = {}  # {}\n", entry.value, entry.source));
        }
    } else {
        for (key, entry) in merged.iter() {
            out.push_str(&format!("{key} = {}\n", entry.value));
        }
    }
    out
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let options = match parse_args(args.into_iter()) {
        Ok(options) => options,
        Err(message) => {
            if message.is_empty() {
                print!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            eprintln!("error: {message}");
            eprint!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let mut layers = Vec::new();
    for file in &options.files {
        match load(file) {
            Ok(layer) => layers.push(layer),
            Err(message) => {
                eprintln!("error: {message}");
                return ExitCode::from(2);
            }
        }
    }
    let merged = merge_layers(&layers);
    print!("{}", render(&merged, &options));
    ExitCode::SUCCESS
}
