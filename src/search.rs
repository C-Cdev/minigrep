use rayon::prelude::*;
use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};
use colored::Colorize;

/// Representa uma ocorrência (match) encontrada dentro de um arquivo.
#[derive(Debug, Clone)]
pub struct SearchMatch {
    pub path: PathBuf,
    pub lineNumber: usize,
    pub columnNumber: usize,
    pub lineContent: String,
}

/// Busca ocorrências em um único arquivo no disco.
/// Retorna um Vec vazio se o arquivo não for UTF-8 válido (ex: imagens/binários)
/// ou não puder ser lido.
fn searchInFile(filePath: &Path, regex: &Regex) -> Vec<SearchMatch> {
    let content = match fs::read_to_string(filePath) {
        Ok(text) => text,
        Err(_) => return Vec::new(),
    };

    searchInContent(filePath, &content, regex)
}

/// Função pura: busca todas as linhas que casam com a regex em uma string na memória.
/// Ideal para testes unitários sem depender de I/O de disco.
fn searchInContent(filePath: &Path, content: &str, regex: &Regex) -> Vec<SearchMatch> {
    let mut matches = Vec::new();

    for (lineIndex, line) in content.lines().enumerate() {
        if let Some(found) = regex.find(line) {
            matches.push(SearchMatch {
                path: filePath.to_path_buf(),
                lineNumber: lineIndex + 1,
                columnNumber: found.start() + 1,
                lineContent: line.to_string(),
            });
        }
    }

    matches
}
/// Busca sequencial (1 thread) — usada com a flag `--single` para comparação.
pub fn searchSequential(files: &[PathBuf], regex: &Regex) -> Vec<SearchMatch> {
    files
        .iter()
        .flat_map(|path| searchInFile(path, regex))
        .collect()
}

/// Busca paralela (todas as threads da CPU) usando `rayon` e work-stealing.
/// O compilador garante que `&Regex` é `Sync` e `PathBuf` é `Send`,
/// então não há risco de data race.
pub fn searchParallel(files: &[PathBuf], regex: &Regex) -> Vec<SearchMatch> {
    files
        .par_iter()
        .flat_map(|path| searchInFile(path, regex))
        .collect()
}

/// Destaca todas as ocorrências do regex dentro de uma linha usando
/// vermelho em negrito (de acordo com o código ANSI).
pub fn highlightLine(line: &str, regex: &Regex) -> String {
    regex
        .replace_all(line, |caps: &regex::Captures| {
            caps[0].red().bold().to_string()
        })
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use regex::RegexBuilder;

    #[test]
    fn findsMatchingLinesWithExactLineAndColumn() {
        let content = "\
fn main() {
    let value = 42;
    println!(\"{value}\");
}
";
        let regex = Regex::new("let").unwrap();
        let matches = searchInContent(Path::new("sample.rs"), content, &regex);

        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].lineNumber, 2);
        assert_eq!(matches[0].columnNumber, 5); // 4 espaços + índice 1-based
        assert!(matches[0].lineContent.contains("let value = 42;"));
    }

    #[test]
    fn supportsCaseInsensitiveRegex() {
        let content = "TODO: refatorar\ntodo: testar\nfn ok() {}";
        let regex = RegexBuilder::new("todo")
            .case_insensitive(true)
            .build()
            .unwrap();

        let matches = searchInContent(Path::new("notes.rs"), content, &regex);

        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0].lineNumber, 1);
        assert_eq!(matches[1].lineNumber, 2);
    }

    #[test]
    fn returnsEmptyWhenNoMatchesFound() {
        let content = "pub struct Engine {}\n";
        let regex = Regex::new("not_present").unwrap();

        let matches = searchInContent(Path::new("engine.rs"), content, &regex);

        assert!(matches.is_empty());
    }

    #[test]
    fn highlightsAllMatchesInSameLine() {
        colored::control::set_override(true);
        let regex = Regex::new("fn").unwrap();
        let line = "fn call(fn_name: &str)";

        let highlighted = highlightLine(line, &regex);

        // Deve conter o código ANSI de reset pelo menos duas vezes (uma para cada 'fn')
        assert_eq!(highlighted.matches("\x1b[0m").count(), 2);
        assert!(highlighted.contains("call("));
    }
}