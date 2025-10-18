use clap::Parser;

#[derive(Parser)]
#[command(name = "file-renamer")]
pub struct Cli {
    /// The directory to process
    #[arg(short, long)]
    pub directory: String,

    /// The renaming rule
    #[arg(short, long)]
    pub rule: String,
}