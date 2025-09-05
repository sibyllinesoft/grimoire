//! Budget enforcement for resource-constrained CLI operations

use crate::LensError;
use std::time::{Duration, Instant};

/// Resource budget constraints
#[derive(Debug, Clone)]
pub struct Budget {
    /// Maximum CPU time in milliseconds
    pub cpu_ms: u64,
    /// Maximum memory usage in MB
    pub memory_mb: u64,
    /// Wall clock timeout in milliseconds
    pub wall_ms: u64,
}

impl Default for Budget {
    fn default() -> Self {
        Self {
            cpu_ms: 200,
            memory_mb: 256,
            wall_ms: 1000,
        }
    }
}

impl Budget {
    pub fn new(cpu_ms: u64, memory_mb: u64, wall_ms: u64) -> Self {
        Self {
            cpu_ms,
            memory_mb,
            wall_ms,
        }
    }
}

/// Budget enforcement tracker
#[derive(Debug)]
pub struct BudgetEnforcer {
    budget: Budget,
    start_time: Instant,
    cpu_start: Duration,
}

impl BudgetEnforcer {
    /// Create a new budget enforcer and start tracking
    pub fn new(budget: Budget) -> Self {
        Self {
            budget,
            start_time: Instant::now(),
            cpu_start: get_cpu_time(),
        }
    }

    /// Check if the wall clock budget has been exceeded
    pub fn check_wall_time(&self) -> Result<(), LensError> {
        let elapsed_ms = self.start_time.elapsed().as_millis() as u64;
        if elapsed_ms > self.budget.wall_ms {
            return Err(LensError::BudgetExceeded {
                resource: format!("wall_time ({}ms > {}ms)", elapsed_ms, self.budget.wall_ms),
            });
        }
        Ok(())
    }

    /// Check if the CPU time budget has been exceeded
    pub fn check_cpu_time(&self) -> Result<(), LensError> {
        let elapsed_cpu = get_cpu_time() - self.cpu_start;
        let elapsed_ms = elapsed_cpu.as_millis() as u64;
        if elapsed_ms > self.budget.cpu_ms {
            return Err(LensError::BudgetExceeded {
                resource: format!("cpu_time ({}ms > {}ms)", elapsed_ms, self.budget.cpu_ms),
            });
        }
        Ok(())
    }

    /// Check memory usage (placeholder - would need platform-specific implementation)
    pub fn check_memory(&self) -> Result<(), LensError> {
        // TODO: Implement actual memory checking
        // For now, this is a no-op placeholder
        Ok(())
    }

    /// Check all budget constraints
    pub fn check_all(&self) -> Result<(), LensError> {
        self.check_wall_time()?;
        self.check_cpu_time()?;
        self.check_memory()?;
        Ok(())
    }

    /// Get current timing information
    pub fn get_timing(&self) -> (u64, u64) {
        let wall_ms = self.start_time.elapsed().as_millis() as u64;
        let cpu_ms = (get_cpu_time() - self.cpu_start).as_millis() as u64;
        (wall_ms, cpu_ms)
    }

    /// Check if we're approaching the budget limits (80% threshold)
    pub fn is_approaching_limit(&self) -> bool {
        let (wall_ms, cpu_ms) = self.get_timing();
        let wall_pct = (wall_ms as f64 / self.budget.wall_ms as f64) * 100.0;
        let cpu_pct = (cpu_ms as f64 / self.budget.cpu_ms as f64) * 100.0;
        
        wall_pct > 80.0 || cpu_pct > 80.0
    }
}

/// Get current CPU time (placeholder implementation)
fn get_cpu_time() -> Duration {
    // TODO: Implement actual CPU time tracking
    // This would need platform-specific code using:
    // - Linux: /proc/self/stat or clock_gettime(CLOCK_PROCESS_CPUTIME_ID)
    // - macOS: getrusage() or mach task info
    // - Windows: GetProcessTimes()
    
    // For now, return zero as placeholder
    Duration::from_millis(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_budget_creation() {
        let budget = Budget::new(100, 128, 500);
        assert_eq!(budget.cpu_ms, 100);
        assert_eq!(budget.memory_mb, 128);
        assert_eq!(budget.wall_ms, 500);
    }

    #[test]
    fn test_budget_enforcer() {
        let budget = Budget::new(1000, 256, 2000);
        let enforcer = BudgetEnforcer::new(budget);
        
        // Should not exceed budget immediately
        assert!(enforcer.check_wall_time().is_ok());
        assert!(enforcer.check_cpu_time().is_ok());
    }

    #[test]
    fn test_approaching_limit() {
        let budget = Budget::new(10, 256, 20); // Very small budget
        let enforcer = BudgetEnforcer::new(budget);
        
        // With very small budget, we shouldn't be approaching limit immediately
        // (since CPU time is placeholder returning 0)
        let approaching = enforcer.is_approaching_limit();
        // Can't assert specific value since timing depends on execution
    }
}