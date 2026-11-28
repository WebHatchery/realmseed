# Realmseed TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Finish inspector and event layout verification.** At 1920x1080, exercise long event
  choices, dense active issues and completed effects, and ending actions with agent input. Fix
  reproduced clipping or inaccessible controls. Ordinary seeded states were visually reviewed;
  captures alone do not establish interaction or dense/long-content coverage.

- [ ] **P1 — Exercise disclosure and focus controls with agent input.** In a local browser build,
  verify guidance dismissal/Help reopening, site/event Details, focus selection, and
  history/completed paging. Prevent releases from activating the map beneath a panel and preserve
  selection after resize.

- [ ] **P2 — Verify the full 80-season campaign and recovery path.** Use reproducible council
  choices and local input to reach success/failure endings, save/reload around events, and
  cancel/confirm Restart or Title. Diagnose inaccessible mandatory decisions or duplicated seasonal
  effects.

- [ ] **P2 — Update the cleanup evidence from the current build.** Reconcile
  `docs/ui-cleanup-verification.md` and `docs/ui-subtraction-audit.md` after the checks, replacing
  equivalent images and listing concrete remaining defects instead of reopening completed disclosure
  work.
