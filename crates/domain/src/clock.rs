//! Time source port.

use chrono::{DateTime, Utc};

/// Provides the current time to the application.
///
/// Implements the **Strategy** pattern: production code uses a system clock
/// while tests inject a fixed clock, which keeps time-dependent logic
/// deterministic.
pub trait Clock: Send + Sync {
    /// Returns the current instant in UTC.
    fn now(&self) -> DateTime<Utc>;
}
