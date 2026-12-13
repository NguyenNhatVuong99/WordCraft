//! UDA Quest foundation.
//!
//! Domain rules and application state do not depend on egui or filesystem APIs. The
//! WordCraft adapter is the only module that knows about `wordcraft_engine::Session`.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

pub mod adapter;
pub mod application;
pub mod domain;
pub mod persistence;

pub use adapter::{EngineCommandAdapter, EngineDocumentAdapter};
pub use application::{QuestController, QuestIntent, QuestRoute};
pub use domain::{
    Achievement, CriterionSpec, DocumentSnapshot, LessonDefinition, LessonId, LevelProgress, LevelRule, ProgressState, QuestMode, Reward,
    ScorePolicy, ValidationReport,
};
pub use persistence::{JsonProgressStore, ProgressStore, ProgressStoreError};
