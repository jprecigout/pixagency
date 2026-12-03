//! Infrastructure layer of Pixagency.
//!
//! Provides the **Adapters** that implement the domain ports: storage and
//! time source. The composition root (server binary) chooses which ones to
//! plug in.

mod in_memory_repository;
mod system_clock;

pub use in_memory_repository::InMemorySessionRepository;
pub use system_clock::SystemClock;
