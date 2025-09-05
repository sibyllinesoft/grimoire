//! Runtime utilities for Lens CLI tools - eliminating boilerplate
//!
//! This module provides common runtime patterns used across all CLI tools,
//! including tracing initialization, error handling, and budget enforcement.

use crate::{exit_codes, Budget, BudgetEnforcer, CommonArgs, LensClient};
use anyhow::Result;
use std::future::Future;
use tracing::error;

/// Initialize tracing subscriber based on CommonArgs
pub fn init_tracing(common: &CommonArgs) {
    let level = if common.debug {
        tracing::Level::DEBUG
    } else if common.quiet {
        tracing::Level::WARN
    } else {
        tracing::Level::INFO
    };

    let subscriber = tracing_subscriber::FmtSubscriber::builder()
        .with_max_level(level)
        .finish();

    tracing::subscriber::set_global_default(subscriber)
        .expect("Failed to set global tracing subscriber");
}

/// Create a LensClient from CommonArgs
pub fn create_client(common: &CommonArgs) -> LensClient {
    LensClient::new(common.spi_url.clone(), 5000)
}

/// Create a BudgetEnforcer from CommonArgs
pub fn create_budget_enforcer(common: &CommonArgs) -> BudgetEnforcer {
    let budget = Budget {
        cpu_ms: common.budget_ms,
        memory_mb: common.budget_mb,
        wall_ms: 60000, // Default 60 second wall time limit
    };
    BudgetEnforcer::new(budget)
}

/// Standard CLI runner that handles tracing setup, budget enforcement, and error handling
///
/// This eliminates the boilerplate main function pattern used across all tools:
/// ```ignore
/// use lens_cli_sdk::runtime::run_cli_tool;
/// use lens_cli_sdk::CommonArgs;
/// use clap::Parser;
///
/// #[derive(Parser)]
/// struct Args {
///     #[command(flatten)]
///     common: CommonArgs,
///     // tool-specific args...
/// }
///
/// async fn tool_main(args: Args) -> anyhow::Result<()> {
///     // tool-specific logic
///     Ok(())
/// }
///
/// #[tokio::main]
/// async fn main() {
///     let args = Args::parse();
///     run_cli_tool(args.common, tool_main(args)).await;
/// }
/// ```
pub async fn run_cli_tool<F>(common: CommonArgs, future: F)
where
    F: Future<Output = Result<()>>,
{
    init_tracing(&common);

    let _enforcer = create_budget_enforcer(&common);
    // Budget enforcer is created but enforcement is left to individual tools
    // as they have different patterns for when to check budgets

    match future.await {
        Ok(()) => std::process::exit(exit_codes::SUCCESS),
        Err(err) => {
            error!("Tool execution failed: {}", err);

            // Check for specific error types and map to appropriate exit codes
            let exit_code = if err.to_string().contains("timeout") {
                exit_codes::TIMEOUT
            } else if err.to_string().contains("verification") {
                exit_codes::VERIFICATION_FAILED
            } else if err.to_string().contains("usage") || err.to_string().contains("argument") {
                exit_codes::USAGE_ERROR
            } else {
                exit_codes::GENERAL_ERROR
            };

            std::process::exit(exit_code);
        }
    }
}

/// Convenience macro for the standard CLI tool main function
///
/// Usage:
/// ```rust,ignore
/// lens_cli_main!(Args, tool_main);
/// ```
///
/// Expands to the standard tokio main function with proper error handling
#[macro_export]
macro_rules! lens_cli_main {
    ($args_type:ty, $main_fn:ident) => {
        #[tokio::main]
        async fn main() {
            let args = <$args_type as clap::Parser>::parse();
            $crate::runtime::run_cli_tool(args.common.clone(), $main_fn(args)).await;
        }
    };
}
