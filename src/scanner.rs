use ignore::WalkBuilder;
use std::path::{Path, PathBuf};

/// Percorre recursivamente o caminho alvo respeitando `.gitignore`
/// e retorna a lista de arquivos comuns encontrados.
pub fn scanFiles(rootPath: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();

    for entryResult in WalkBuilder::new(rootPath).build() {
        let entry = match entryResult {
            Ok(validEntry) => validEntry,
            Err(_) => continue,
        };

        let entryPath = entry.path();
        if entryPath.is_file() {
            files.push(entryPath.to_path_buf());
        }
    }

    files
}