# UDA Quest - Phase 01 requirements

## Scope

Phase 01 establishes architecture and contracts only. It does not implement the ribbon, a Quest panel,
lesson content, demo, practice or challenge UI.

## Invariants

- WordCraft remains the authoritative owner of document state, editing and undo.
- Quest domain code has no egui or filesystem dependency.
- Quest persistence stores verified achievements and XP only; it performs no grading.
- A lesson cannot grant XP twice.
- A prerequisite unlock requires an existing verified achievement.
- A later undo may invalidate live attempt criteria but does not erase an earned achievement.
- Demo and practice/challenge document isolation will be enforced in later phases with this adapter seam.

## Deferred decisions

The following owner decisions are required before Phase 05 implementation:

- WORD-001 lesson objective and criteria
- Challenge pass/perfect thresholds
- WORD-001 reward XP
- Level formula and XP threshold
- The document isolation mechanism approved for practice and demo

These values are not invented in Phase 01.
