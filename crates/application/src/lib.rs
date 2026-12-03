//! Application layer of Pixagency.
//!
//! Exposes the use cases through the [`SessionUseCases`] input port, consumed
//! by the web layer, and its implementation [`SessionService`]. Claude Code
//! hook events are translated by an anti-corruption layer before reaching the
//! domain. The crate only depends on the domain ports, never on concrete
//! adapters.

mod error;
mod hook_translation;
mod session_service;
mod use_cases;

pub use error::ApplicationError;
pub use session_service::SessionService;
pub use use_cases::{HookEvent, HookOutcome, ReportSession, SessionUseCases};
