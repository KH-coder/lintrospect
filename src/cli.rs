use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "lintrospect",
    version,
    about = "Record AI agent mistakes and turn repeated tags into deterministic checks"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Record a mistake
    Log {
        /// Reusable kebab-case tag for the kind of mistake
        #[arg(long)]
        tag: String,
        /// Short description of what went wrong
        #[arg(long)]
        summary: String,
        /// Where the correction came from
        #[arg(long)]
        source: Option<String>,
    },
    /// List tags that reached 2 mistakes without a rule; exit 1 if any
    Check,
    /// Register a deterministic check for a tag
    RegisterRule {
        /// Unique rule identifier
        #[arg(long)]
        id: String,
        /// Tag this rule covers
        #[arg(long)]
        tag: String,
        /// Existing project file that enforces the check (not an instruction doc)
        #[arg(long)]
        enforced_by: PathBuf,
        /// What the check enforces
        #[arg(long)]
        description: String,
    },
    /// List all rules and uncovered tags
    List,
}
