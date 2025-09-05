//! Lens CLI SDK - Shared foundation for agent-grade CLI tools
//!
//! This library provides the core contracts, types, and utilities shared across
//! all Lens CLI tools, including SPI client access, JSONL output formatting,
//! budget enforcement, and stable reference handling.

pub mod budget;
pub mod client;
pub mod output;
pub mod refs;
pub mod refs_utils;
pub mod runtime;
pub mod types;

pub use budget::{Budget, BudgetEnforcer};
pub use client::{LensClient, LensError};
pub use output::{JsonlOutput, OutputFormat};
pub use refs::{LensRef, RefResolver};
pub use refs_utils::{collect_all_refs, read_refs_from_file, validate_refs_not_empty};
pub use runtime::{create_budget_enforcer, create_client, init_tracing, run_cli_tool};
pub use types::*;

/// CLI exit codes used across all tools
pub mod exit_codes {
    pub const SUCCESS: i32 = 0;
    pub const GENERAL_ERROR: i32 = 1;
    pub const USAGE_ERROR: i32 = 2;
    pub const TIMEOUT: i32 = 3;
    pub const VERIFICATION_FAILED: i32 = 4;
}

/// Common CLI arguments that all tools should support
#[derive(clap::Parser, Debug, Clone)]
pub struct CommonArgs {
    /// Lens SPI endpoint URL
    #[arg(
        long,
        env = "LENS_SPI_URL",
        default_value = "http://localhost:3000/v1/spi"
    )]
    pub spi_url: String,

    /// Output format
    #[arg(long, default_value = "jsonl")]
    pub format: OutputFormat,

    /// Enable strict mode (fail fast on ambiguity)
    #[arg(long, default_value_t = true)]
    pub strict: bool,

    /// CPU budget in milliseconds
    #[arg(long, default_value_t = 200)]
    pub budget_ms: u64,

    /// Memory budget in MB
    #[arg(long, default_value_t = 256)]
    pub budget_mb: u64,

    /// Enable debug tracing
    #[arg(long)]
    pub debug: bool,

    /// Quiet mode (suppress non-essential output)
    #[arg(long, short)]
    pub quiet: bool,
}
