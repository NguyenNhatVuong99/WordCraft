# UDA Quest architecture

## Boundary

UDA Quest is implemented as `crates/uda-quest`, an L5 WordCraft workspace crate.

- `domain.rs`: typed lesson, mode, document snapshot, validation, scoring and progress contracts
- `application.rs`: one typed panel/controller owner and selected-lesson versus active-attempt state
- `adapter.rs`: minimal bridge to `wordcraft_engine::Session`
- `persistence.rs`: versioned JSON progress storage
- `lib.rs`: public module boundary

The domain and application modules contain no egui, filesystem or engine types.

## WordCraft integration seam

The app/UI will hold the existing `Session` and call Quest traits. The engine remains responsible for:

- all document mutations
- command dispatch
- undo/redo
- document identity and revisions

Phase 01 provides `EngineDocumentAdapter` and `EngineCommandAdapter` implementations for `Session`.
No UI or ribbon changes were made in this phase.

## Persistence

Progress JSON uses a top-level `schema_version` and contains only XP and achieved lesson records.
Writes use a temporary file before replacement. Load returns empty progress for a missing file,
rejects unsupported schema versions and reports invalid JSON.

## Later integration

The L6 UI crate may depend on this L5 crate. The desktop app may own the controller and pass
read-only view data to egui. Lesson definitions and validation implementations remain separate
from persistence and UI.
