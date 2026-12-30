use clap::Parser;
use std::path::PathBuf;

/// Argumentos de linha de comando para o Mini-Grep Paralelo
#[derive(Parser, Debug)]
#[command(name = "minigrep")]
#[command(author, version, about = "A fast parallel grep tool written in Rust.", long_about = None)]
pub struct CliArgs {
    /// Padrão de texto ou expressão regular a ser buscado
    pub pattern: String,

    /// Diretório ou arquivo alvo da busca
    #[arg(default_value = ".")]
    pub targetPath: PathBuf,

    /// Ignora diferença entre maiúsculas e minúsculas (case-insensitive)
    #[arg(short, long)]
    pub ignoreCase: bool,

    /// Executa a busca em modo sequencial (single-thread) para comparação de desempenho
    #[arg(long)]
    pub single: bool,
}