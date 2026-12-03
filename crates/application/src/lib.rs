//! Application layer of Pixagency.
//!
//! Exposes the use cases through the [`SessionUseCases`] input port, consumed
//! by the web layer, and its implementation [`SessionService`]. It only
//! depends on the domain ports, never on concrete adapters.

mod error;
mod session_service;
mod use_cases;

pub use error::ApplicationError;
pub use session_service::SessionService;
pub use use_cases::{ReportSession, SessionUseCases};
