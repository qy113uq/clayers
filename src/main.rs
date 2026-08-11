//! Command line front end for the clayers config merger.

use clayers::merge::merge_layers;
use clayers::parse::{parse_document, Layer};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "\
clayers - merge layered key-value configuration

usage:
    clayers <base.conf> [override.conf ...]
";

fn load(name: &PathBuf) -> Result<(String, Layer), String> {
    let text = fs::read_to_string(name).map_err(|err| format!("{}: {err}", name.display()))?;
    let layer = parse_document(&text).map_err(|err| format!("{}: {err}", name.display()))?;
    Ok((name.display().to_string(), layer))
}

fn main() -> ExitCode {
    let files: Vec<PathBuf> = env::args().skip(1).map(PathBuf::from).collect();
    if files.is_empty() {
        eprint!("{USAGE}");
        return ExitCode::from(2);
    }
    let mut layers = Vec::new();
    for file in &files {
        match load(file) {
            Ok(layer) => layers.push(layer),
            Err(message) => {
                eprintln!("error: {message}");
                return ExitCode::from(2);
            }
        }
    }
    let merged = merge_layers(&layers);
    for (key, entry) in merged.iter() {
        println!("{key} = {}", entry.value);
    }
    ExitCode::SUCCESS
}
