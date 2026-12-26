use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use cli_duplicate_finder::find_duplicates;

#[derive(Parser, Debug)]
#[command(
    name = "cli-duplicate-finder",
    version,
    about = "Find duplicate files using size pre-filtering and SHA-256"
)]
struct Cli {
    /// Minimum file size in bytes to consider
    #[arg(short = 'm', long = "min-size", default_value_t = 1)]
    min_size: u64,

    /// Directories to scan (defaults to current directory)
    #[arg(default_value = ".")]
    paths: Vec<PathBuf>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match find_duplicates(&cli.paths, cli.min_size) {
        Ok(groups) => {
            if groups.is_empty() {
                println!("No duplicate files found.");
                return ExitCode::SUCCESS;
            }
            let mut total_reclaimable = 0u64;
            for (idx, g) in groups.iter().enumerate() {
                let waste = g.size * (g.paths.len() as u64 - 1);
                total_reclaimable += waste;
                println!(
                    "Group {} | {} bytes each | sha256:{}...",
                    idx + 1,
                    g.size,
                    &g.hash[..12]
                );
                for p in &g.paths {
                    println!("  {}", p.display());
                }
            }
            println!(
                "\nFound {} duplicate group(s), {} bytes reclaimable.",
                groups.len(),
                total_reclaimable
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("cli-duplicate-finder: {err}");
            ExitCode::FAILURE
        }
    }
}
