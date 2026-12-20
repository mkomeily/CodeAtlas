use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use codeatlas_php::{Analysis, PhpParser};
use serde::Serialize;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::ExitCode,
};
use walkdir::{DirEntry, WalkDir};

const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;

#[derive(Parser)]
#[command(name = "codeatlas", version, about = "Explore PHP source code locally")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Print the Tree-sitter syntax tree for one file.
    Parse { path: PathBuf },
    /// Discover declarations across a PHP directory or file.
    Scan {
        path: PathBuf,
        /// Print structured JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// Export the declarations in a directory or file as JSON.
    Symbols { path: PathBuf },
}

#[derive(Serialize)]
struct FileReport {
    path: String,
    #[serde(flatten)]
    analysis: Analysis,
}

#[derive(Serialize)]
struct ScanReport {
    schema_version: u32,
    files: Vec<FileReport>,
    skipped: Vec<String>,
}

fn read_source(path: &Path) -> Result<String> {
    let file = fs::File::open(path).with_context(|| format!("open {}", path.display()))?;
    let mut bytes = Vec::new();
    file.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        bail!("file exceeds 2 MiB");
    }
    String::from_utf8(bytes).context("file is not valid UTF-8")
}

fn is_php(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("php"))
}

fn include_entry(entry: &DirEntry) -> bool {
    entry.depth() == 0
        || !entry.file_type().is_dir()
        || !matches!(
            entry.file_name().to_str(),
            Some(".git" | "vendor" | "node_modules" | "target" | ".codeatlas")
        )
}

fn scan(path: &Path) -> Result<ScanReport> {
    let metadata =
        fs::symlink_metadata(path).with_context(|| format!("inspect {}", path.display()))?;
    if metadata.is_symlink() {
        bail!("root must not be a symbolic link");
    }
    let mut report = ScanReport {
        schema_version: 1,
        files: Vec::new(),
        skipped: Vec::new(),
    };
    let mut parser = PhpParser::new()?;
    if metadata.is_file() {
        if !is_php(path) {
            bail!("expected a .php file");
        }
        report.files.push(FileReport {
            path: path.display().to_string(),
            analysis: parser.analyze(&read_source(path)?)?,
        });
    } else if metadata.is_dir() {
        for entry in WalkDir::new(path)
            .follow_links(false)
            .sort_by_file_name()
            .into_iter()
            .filter_entry(include_entry)
        {
            match entry {
                Ok(entry) if entry.file_type().is_file() && is_php(entry.path()) => {
                    let relative = entry
                        .path()
                        .strip_prefix(path)
                        .unwrap_or(entry.path())
                        .display()
                        .to_string();
                    match read_source(entry.path()).and_then(|s| parser.analyze(&s)) {
                        Ok(analysis) => report.files.push(FileReport {
                            path: relative,
                            analysis,
                        }),
                        Err(err) => report.skipped.push(format!("{relative}: {err:#}")),
                    }
                }
                Ok(_) => {}
                Err(err) => report.skipped.push(err.to_string()),
            }
        }
    } else {
        bail!("root must be a regular file or directory");
    }
    Ok(report)
}

fn print_report(report: &ScanReport, json: bool) -> Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(report)?);
    } else {
        for file in &report.files {
            println!(
                "{}{}",
                file.path,
                if file.analysis.has_syntax_errors {
                    " [syntax errors]"
                } else {
                    ""
                }
            );
            for symbol in &file.analysis.symbols {
                println!(
                    "  {:>4}  {:?}  {}",
                    symbol.line, symbol.kind, symbol.qualified_name
                );
            }
        }
        let count: usize = report.files.iter().map(|f| f.analysis.symbols.len()).sum();
        println!(
            "{} files, {} symbols, {} skipped",
            report.files.len(),
            count,
            report.skipped.len()
        );
        for warning in &report.skipped {
            eprintln!("warning: {warning}");
        }
    }
    Ok(())
}

fn run() -> Result<()> {
    match Cli::parse().command {
        Command::Parse { path } => {
            if !fs::symlink_metadata(&path)?.is_file() || !is_php(&path) {
                bail!("expected a regular .php file (not a symlink)");
            }
            let tree = PhpParser::new()?.parse(&read_source(&path)?)?;
            println!("{}", tree.root_node().to_sexp());
            if tree.root_node().has_error() {
                eprintln!("warning: tree contains syntax errors");
            }
        }
        Command::Scan { path, json } => print_report(&scan(&path)?, json)?,
        Command::Symbols { path } => print_report(&scan(&path)?, true)?,
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}
