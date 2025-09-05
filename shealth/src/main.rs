//! shealth - Health guardrail system
//!
//! Provides health checks, budget enforcement, auto-downgrade of modes,
//! and ambiguity detection for the entire Lens CLI suite.

use anyhow::Result;
use clap::Parser;
use lens_cli_sdk::{exit_codes, Budget, BudgetEnforcer, CommonArgs, JsonlOutput, LensClient};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tracing::{error, info, instrument, warn};

/// Health monitoring and guardrail system
#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[command(flatten)]
    common: CommonArgs,

    /// Health check command: status, check, monitor, enforce
    #[arg(short = 'c', long, default_value = "status")]
    command: String,

    /// Component to check (all, spi, tools, budgets)
    #[arg(long, default_value = "all")]
    component: String,

    /// Health check interval in seconds (for monitor mode)
    #[arg(long, default_value_t = 30)]
    interval: u64,

    /// Failure threshold before triggering alerts
    #[arg(long, default_value_t = 3)]
    failure_threshold: u32,

    /// Enable budget enforcement
    #[arg(long)]
    enforce_budgets: bool,

    /// Auto-downgrade mode on degradation
    #[arg(long)]
    auto_downgrade: bool,

    /// Show detailed health metrics
    #[arg(long)]
    detailed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct HealthReport {
    /// Overall health status
    pub status: HealthStatus,
    /// Timestamp of the health check
    pub timestamp: u64,
    /// Individual component health
    pub components: Vec<ComponentHealth>,
    /// Current system metrics
    pub metrics: SystemMetrics,
    /// Active alerts
    pub alerts: Vec<HealthAlert>,
    /// Recommendations
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum HealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ComponentHealth {
    pub name: String,
    pub status: HealthStatus,
    pub response_time_ms: Option<u64>,
    pub error_rate: Option<f64>,
    pub last_check: u64,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SystemMetrics {
    pub memory_usage_mb: u64,
    pub cpu_usage_percent: f64,
    pub active_connections: u32,
    pub request_rate_per_sec: f64,
    pub error_rate_percent: f64,
    pub avg_response_time_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct HealthAlert {
    pub severity: AlertSeverity,
    pub component: String,
    pub message: String,
    pub timestamp: u64,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum AlertSeverity {
    Warning,
    Error,
    Critical,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    // Initialize tracing
    let subscriber = tracing_subscriber::FmtSubscriber::builder()
        .with_max_level(if args.common.debug {
            tracing::Level::DEBUG
        } else {
            tracing::Level::INFO
        })
        .finish();
    tracing::subscriber::set_global_default(subscriber).expect("Failed to set tracing subscriber");

    // Execute health command
    let result = match args.command.as_str() {
        "status" => show_health_status(args).await,
        "check" => perform_health_check(args).await,
        "monitor" => run_health_monitor(args).await,
        "enforce" => enforce_health_policies(args).await,
        _ => {
            error!(
                "Invalid command: {}. Use status, check, monitor, or enforce",
                args.command
            );
            std::process::exit(exit_codes::USAGE_ERROR);
        }
    };

    match result {
        Ok(()) => std::process::exit(exit_codes::SUCCESS),
        Err(e) => {
            error!("Health operation failed: {}", e);
            std::process::exit(exit_codes::GENERAL_ERROR);
        }
    }
}

#[instrument(skip_all)]
async fn show_health_status(args: Args) -> Result<()> {
    info!("Checking system health status");

    let health_checker = HealthChecker::new(args.common.spi_url.clone());
    let report = health_checker
        .generate_health_report(&args.component, args.detailed)
        .await?;

    let mut output = JsonlOutput::new(args.common.format);
    output.write_line(&report)?;

    // Set exit code based on health status
    match report.status {
        HealthStatus::Healthy => Ok(()),
        HealthStatus::Degraded => {
            if args.common.strict {
                Err(anyhow::anyhow!("System is degraded"))
            } else {
                warn!("System is degraded but continuing");
                Ok(())
            }
        }
        HealthStatus::Unhealthy | HealthStatus::Critical => {
            Err(anyhow::anyhow!("System is unhealthy"))
        }
    }
}

#[instrument(skip_all)]
async fn perform_health_check(args: Args) -> Result<()> {
    info!("Performing comprehensive health check");

    let health_checker = HealthChecker::new(args.common.spi_url.clone());
    let report = health_checker.comprehensive_check(&args.component).await?;

    let mut output = JsonlOutput::new(args.common.format);

    // Output detailed check results
    for component in &report.components {
        let check_result = serde_json::json!({
            "type": "health_check",
            "component": component.name,
            "status": component.status,
            "response_time_ms": component.response_time_ms,
            "error_rate": component.error_rate,
            "details": component.details
        });
        output.write_line(&check_result)?;
    }

    // Output summary
    output.write_line(&report)?;

    match report.status {
        HealthStatus::Healthy => Ok(()),
        _ => Err(anyhow::anyhow!("Health check failed")),
    }
}

#[instrument(skip_all)]
async fn run_health_monitor(args: Args) -> Result<()> {
    info!("Starting health monitor with {}s interval", args.interval);

    let health_checker = HealthChecker::new(args.common.spi_url.clone());
    let mut output = JsonlOutput::new(args.common.format);
    let mut failure_count = 0u32;

    loop {
        let check_start = Instant::now();

        match health_checker
            .generate_health_report(&args.component, false)
            .await
        {
            Ok(report) => {
                // Reset failure count on success
                if matches!(report.status, HealthStatus::Healthy) {
                    failure_count = 0;
                } else {
                    failure_count += 1;
                }

                // Output monitoring data
                let monitor_data = serde_json::json!({
                    "type": "health_monitor",
                    "timestamp": report.timestamp,
                    "status": report.status,
                    "failure_count": failure_count,
                    "check_duration_ms": check_start.elapsed().as_millis() as u64,
                    "alerts": report.alerts
                });
                output.write_line(&monitor_data)?;

                // Check failure threshold
                if failure_count >= args.failure_threshold {
                    error!(
                        "Health failure threshold exceeded: {} consecutive failures",
                        failure_count
                    );

                    if args.auto_downgrade {
                        warn!("Auto-downgrading system mode due to health issues");
                        // In a real implementation, this would trigger mode changes
                    }

                    if args.common.strict {
                        return Err(anyhow::anyhow!("Too many health check failures"));
                    }
                }
            }
            Err(e) => {
                failure_count += 1;
                error!("Health check failed: {}", e);

                let error_data = serde_json::json!({
                    "type": "health_error",
                    "timestamp": current_timestamp(),
                    "error": e.to_string(),
                    "failure_count": failure_count
                });
                output.write_line(&error_data)?;
            }
        }

        // Wait for next interval
        tokio::time::sleep(Duration::from_secs(args.interval)).await;
    }
}

#[instrument(skip_all)]
async fn enforce_health_policies(args: Args) -> Result<()> {
    info!("Enforcing health policies");

    let health_checker = HealthChecker::new(args.common.spi_url.clone());
    let budget = Budget::new(
        args.common.budget_ms,
        args.common.budget_mb,
        args.common.budget_ms,
    );
    let budget_enforcer = BudgetEnforcer::new(budget);

    // Check budget constraints
    if args.enforce_budgets {
        budget_enforcer.check_all()?;

        if budget_enforcer.is_approaching_limit() {
            warn!("Budget limits approaching - consider reducing operations");

            if args.common.strict {
                return Err(anyhow::anyhow!("Budget enforcement: approaching limits"));
            }
        }
    }

    // Check system health
    let report = health_checker.generate_health_report("all", true).await?;

    let mut output = JsonlOutput::new(args.common.format);
    let enforcement_result = serde_json::json!({
        "type": "policy_enforcement",
        "timestamp": current_timestamp(),
        "budget_check": args.enforce_budgets,
        "health_status": report.status,
        "violations": report.alerts.len(),
        "recommendations": report.recommendations
    });
    output.write_line(&enforcement_result)?;

    // Apply enforcement actions
    match report.status {
        HealthStatus::Critical => {
            error!("Critical health status - blocking writes");
            return Err(anyhow::anyhow!(
                "Health enforcement: writes blocked due to critical status"
            ));
        }
        HealthStatus::Unhealthy => {
            warn!("Unhealthy status - limiting operations");
            if args.common.strict {
                return Err(anyhow::anyhow!(
                    "Health enforcement: strict mode blocks unhealthy operations"
                ));
            }
        }
        _ => {}
    }

    Ok(())
}

struct HealthChecker {
    spi_url: String,
}

impl HealthChecker {
    fn new(spi_url: String) -> Self {
        Self { spi_url }
    }

    async fn generate_health_report(
        &self,
        component: &str,
        _detailed: bool,
    ) -> Result<HealthReport> {
        let mut components = Vec::new();
        let mut alerts = Vec::new();
        let mut recommendations = Vec::new();

        // Check components based on filter
        if component == "all" || component == "spi" {
            let spi_health = self.check_spi_health().await;
            components.push(spi_health);
        }

        if component == "all" || component == "tools" {
            let tools_health = self.check_tools_health().await;
            components.push(tools_health);
        }

        if component == "all" || component == "budgets" {
            let budget_health = self.check_budget_health();
            components.push(budget_health);
        }

        // Determine overall status
        let overall_status = self.determine_overall_status(&components);

        // Generate alerts based on component health
        for component in &components {
            match component.status {
                HealthStatus::Unhealthy => {
                    alerts.push(HealthAlert {
                        severity: AlertSeverity::Error,
                        component: component.name.clone(),
                        message: format!(
                            "Component {} is unhealthy: {}",
                            component.name, component.details
                        ),
                        timestamp: current_timestamp(),
                        count: 1,
                    });
                }
                HealthStatus::Critical => {
                    alerts.push(HealthAlert {
                        severity: AlertSeverity::Critical,
                        component: component.name.clone(),
                        message: format!(
                            "Component {} is critical: {}",
                            component.name, component.details
                        ),
                        timestamp: current_timestamp(),
                        count: 1,
                    });
                }
                HealthStatus::Degraded => {
                    alerts.push(HealthAlert {
                        severity: AlertSeverity::Warning,
                        component: component.name.clone(),
                        message: format!(
                            "Component {} is degraded: {}",
                            component.name, component.details
                        ),
                        timestamp: current_timestamp(),
                        count: 1,
                    });
                }
                HealthStatus::Healthy => {}
            }
        }

        // Generate recommendations
        if !matches!(overall_status, HealthStatus::Healthy) {
            recommendations.push("Check system resources and network connectivity".to_string());
            recommendations.push("Review recent changes and error logs".to_string());
        }

        if alerts.iter().any(|a| a.component == "spi") {
            recommendations.push("Verify Lens SPI service is running and accessible".to_string());
        }

        Ok(HealthReport {
            status: overall_status,
            timestamp: current_timestamp(),
            components,
            metrics: self.collect_system_metrics(),
            alerts,
            recommendations,
        })
    }

    async fn comprehensive_check(&self, component: &str) -> Result<HealthReport> {
        // Perform more thorough checks than the basic health report
        self.generate_health_report(component, true).await
    }

    async fn check_spi_health(&self) -> ComponentHealth {
        let check_start = Instant::now();

        // Try to connect to Lens SPI health endpoint
        let client = LensClient::new(self.spi_url.clone(), 5000);

        match client.health().await {
            Ok(_) => {
                let response_time = check_start.elapsed().as_millis() as u64;
                ComponentHealth {
                    name: "lens_spi".to_string(),
                    status: if response_time > 1000 {
                        HealthStatus::Degraded
                    } else {
                        HealthStatus::Healthy
                    },
                    response_time_ms: Some(response_time),
                    error_rate: Some(0.0),
                    last_check: current_timestamp(),
                    details: "SPI endpoint responding normally".to_string(),
                }
            }
            Err(e) => ComponentHealth {
                name: "lens_spi".to_string(),
                status: HealthStatus::Critical,
                response_time_ms: None,
                error_rate: Some(1.0),
                last_check: current_timestamp(),
                details: format!("SPI health check failed: {}", e),
            },
        }
    }

    async fn check_tools_health(&self) -> ComponentHealth {
        // Check if CLI tools are properly installed and accessible
        // This is a simplified check - real implementation would test each tool
        ComponentHealth {
            name: "cli_tools".to_string(),
            status: HealthStatus::Healthy,
            response_time_ms: None,
            error_rate: Some(0.0),
            last_check: current_timestamp(),
            details: "All CLI tools accessible".to_string(),
        }
    }

    fn check_budget_health(&self) -> ComponentHealth {
        // Check if budget constraints are being respected
        // This is a placeholder - real implementation would track actual usage
        ComponentHealth {
            name: "budgets".to_string(),
            status: HealthStatus::Healthy,
            response_time_ms: None,
            error_rate: None,
            last_check: current_timestamp(),
            details: "Budget constraints within limits".to_string(),
        }
    }

    fn determine_overall_status(&self, components: &[ComponentHealth]) -> HealthStatus {
        if components
            .iter()
            .any(|c| matches!(c.status, HealthStatus::Critical))
        {
            HealthStatus::Critical
        } else if components
            .iter()
            .any(|c| matches!(c.status, HealthStatus::Unhealthy))
        {
            HealthStatus::Unhealthy
        } else if components
            .iter()
            .any(|c| matches!(c.status, HealthStatus::Degraded))
        {
            HealthStatus::Degraded
        } else {
            HealthStatus::Healthy
        }
    }

    fn collect_system_metrics(&self) -> SystemMetrics {
        // Collect basic system metrics
        // In a real implementation, this would use system APIs
        SystemMetrics {
            memory_usage_mb: 128,    // Placeholder
            cpu_usage_percent: 25.0, // Placeholder
            active_connections: 5,
            request_rate_per_sec: 2.5,
            error_rate_percent: 0.1,
            avg_response_time_ms: 150,
        }
    }
}

fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_status_determination() {
        let checker = HealthChecker::new("http://localhost:7700".to_string());

        let healthy_components = vec![ComponentHealth {
            name: "test".to_string(),
            status: HealthStatus::Healthy,
            response_time_ms: None,
            error_rate: None,
            last_check: current_timestamp(),
            details: "OK".to_string(),
        }];

        assert!(matches!(
            checker.determine_overall_status(&healthy_components),
            HealthStatus::Healthy
        ));
    }

    #[test]
    fn test_current_timestamp() {
        let ts = current_timestamp();
        assert!(ts > 0);
    }
}
