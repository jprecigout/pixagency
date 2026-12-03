//! Domain layer of Pixagency.
//!
//! This crate holds the business model (sessions and their lifecycle) and the
//! *ports* (traits) the outer layers must implement. It depends on no
//! infrastructure crate, following the hexagonal architecture described in
//! `docs/architecture.md`.

mod clock;
mod error;
mod event;
mod repository;
mod session;

pub use clock::Clock;
pub use error::{DomainError, RepositoryError};
pub use event::SessionEvent;
pub use repository::SessionRepository;
pub use session::{Session, SessionId, SessionName, SessionStatus};
