//! Clock adapter backed by the operating system.

use chrono::{DateTime, Utc};
use pixagency_domain::Clock;

/// [`Clock`] implementation reading the system time (concrete **Strategy**).
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}
