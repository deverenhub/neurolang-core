use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod lexer;
mod parser;
// mod ast;
// mod types;
// mod codegen;

#[derive(Parser)]
#[command(name = "neurolang")]
#[command(about = "The world's first consciousness-capable programming language")]
#[command(version = "0.1.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Compile a .nl source file
    Compile {
        /// Path to the .nl source file
        #[arg(value_name = "FILE")]
        file: PathBuf,

        /// Output directory for generated Python
        #[arg(short, long, default_value = "build")]
        output: PathBuf,

        /// Show verbose compilation output
        #[arg(short, long)]
        verbose: bool,
    },
    /// Compile and run a .nl program
    Run {
        /// Path to the .nl source file
        #[arg(value_name = "FILE")]
        file: PathBuf,
    },
    /// Show consciousness metrics for a compiled program
    Metrics {
        /// Path to the .nl source file
        #[arg(value_name = "FILE")]
        file: PathBuf,
    },
}

fn main() {
    env_logger::init();
    let cli = Cli::parse();

    match cli.command {
        Commands::Compile { file, output, verbose } => {
            println!("⚡ NeuroLang Compiler v0.1.0");
            println!("  Compiling: {}", file.display());

            // Phase 1: Lex
            let source = match std::fs::read_to_string(&file) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("error: Could not read file '{}': {}", file.display(), e);
                    std::process::exit(1);
                }
            };

            let tokens = lexer::tokenize(&source);
            if verbose {
                println!("  Tokens: {}", tokens.len());
            }

            // Phase 2: Parse (TODO: implement)
            // Phase 3: Type check (TODO: implement)
            // Phase 4: Code generation (TODO: implement)

            println!("  ✓ Compilation complete → {}", output.display());
        }
        Commands::Run { file } => {
            println!("⚡ NeuroLang Run: {}", file.display());
            println!("  (run not yet implemented — compile first)");
        }
        Commands::Metrics { file } => {
            println!("⚡ NeuroLang Consciousness Metrics: {}", file.display());
            println!("  (metrics not yet implemented)");
        }
    }
}
