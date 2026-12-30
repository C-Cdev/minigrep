#![allow(non_snake_case)]

mod cli;
mod scanner;
mod search;

use anyhow::{Context, Result};
use clap::Parser;
use cli::CliArgs;
use regex::RegexBuilder;
use std::time::Instant;
use colored::Colorize;

fn main() -> Result<()> {
    let cliArgs = CliArgs::parse();

    // Compila a expressão regular uma única vez antes de iniciar a busca
    let regex = RegexBuilder::new(&cliArgs.pattern)
        .case_insensitive(cliArgs.ignoreCase)
        .build()
        .with_context(|| format!("Regex inválida: '{}'", cliArgs.pattern))?;

    let scanStart = Instant::now();
    let files = scanner::scanFiles(&cliArgs.targetPath);
    let scanElapsed = scanStart.elapsed();

    let searchStart = Instant::now();
    let matches = if cliArgs.single {
        search::searchSequential(&files, &regex)
    } else {
        search::searchParallel(&files, &regex)
    };
    let searchElapsed = searchStart.elapsed();

    #[cfg(windows)]
    let _ = colored::control::set_virtual_terminal(true);
    colored::control::set_override(true);

    for m in &matches {
        let highlightedLine = search::highlightLine(m.lineContent.trim_start(), &regex);
        println!(
            "{}:{}:{}  {}",
            m.path.display().to_string().magenta(),
            m.lineNumber.to_string().green(),
            m.columnNumber.to_string().yellow(),
            highlightedLine
        );
    }

    let modeLabel = if cliArgs.single { "single-thread" } else { "paralelo (rayon)" };
    println!(
        "\n--- {} ocorrências em {} arquivos | modo: {} | varredura: {:?} | busca: {:?} ---",
        matches.len(),
        files.len(),
        modeLabel,
        scanElapsed,
        searchElapsed
    );

    Ok(())
}