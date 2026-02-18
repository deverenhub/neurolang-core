use clap::{Parser, Subcommand};
use std::path::PathBuf;

// Import from the library crate (src/lib.rs)
use neurolang::lexer;
use neurolang::compile;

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

            let source = match std::fs::read_to_string(&file) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("error: Could not read file '{}': {}", file.display(), e);
                    std::process::exit(1);
                }
            };

            if verbose {
                let tokens = lexer::tokenize(&source);
                println!("  Tokens: {}", tokens.len());
            }

            match compile(&source) {
                Ok(python) => {
                    std::fs::create_dir_all(&output).ok();
                    let stem = file.file_stem().unwrap_or_default().to_string_lossy();
                    let out_path = output.join(format!("{stem}.py"));
                    std::fs::write(&out_path, &python).unwrap_or_else(|e| {
                        eprintln!("error: Could not write output: {e}");
                        std::process::exit(1);
                    });
                    println!("  ✓ Compiled → {}", out_path.display());
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        Commands::Run { file } => {
            println!("⚡ NeuroLang Run: {}", file.display());
            let source = match std::fs::read_to_string(&file) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("error: Could not read file '{}': {}", file.display(), e);
                    std::process::exit(1);
                }
            };
            match compile(&source) {
                Ok(python) => {
                    // Write to temp file and execute
                    let tmp = std::env::temp_dir().join("neurolang_run.py");
                    std::fs::write(&tmp, &python).unwrap();
                    let status = std::process::Command::new("python3")
                        .arg(&tmp)
                        .status()
                        .unwrap_or_else(|e| {
                            eprintln!("error: Could not run Python: {e}");
                            std::process::exit(1);
                        });
                    if !status.success() {
                        std::process::exit(status.code().unwrap_or(1));
                    }
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        Commands::Metrics { file } => {
            println!("⚡ NeuroLang Consciousness Metrics: {}", file.display());
            println!("  (metrics not yet implemented)");
        }
    }
}
