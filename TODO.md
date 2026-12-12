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

## UI Simplification

Use Carriage Run’s Routes screen as a composition reference. Give the current
choice room, show one selection in depth and leave the artwork exposed.
On dense views aim to cut roughly half the default facts and seven in ten
ornaments. Make lighter cuts on sparse views. Preserve the art, palette,
type, atmosphere, focus cues, danger signals and control sizes.

These are design findings from source and selected snapshots in
`docs/verification/`. Treat fit and input risks as checks pending live
reproduction. For each task compare before and after at desktop and minimum
size, including the embedded browser canvas. Try long translated labels and
enlarged text. Verify selection, disclosure, dismissal and recovery by touch
without hover. Reflow before shrinking anything. Leave options alone.

### P1

- [ ] **Map, roads and settlement** (`src/ui/map.rs`, `src/ui/panel/readouts.rs`, `src/ui/panel/settlement.rs`, `src/ui/panel/site.rs`, `src/ui/routes.rs`).
  Top totals and inspector metrics repeat context. Remove inner readout plates and
  move remote sites to inspection. Keep season, supply, selected site, road
  viability and action cost near the map. Check ford, city and blocked route.

- [ ] **Events and action review** (`src/ui/action_review.rs`, `src/ui/event.rs`, `src/ui/faction.rs`).
  Remove stacked panel headings and defer faction history. Keep proposal,
  consequences, refusal and cancel beside choices. Check long event and blocked
  upgrade with the inspector open.

### P2

- [ ] **Advisor, chronicle and endings** (`src/ui/advisor.rs`, `src/ui/panel/chronicle.rs`, `src/ui/season_report.rs`, `src/ui/endgame.rs`).
  Drop repeated season rules and defer unchanged metrics to Overview. Keep
  stability changes, unresolved danger and advance or verdict together. Check
  dense chronicle and completed campaign.

### P3

- [ ] **Title and campaign** (`src/ui/menu.rs`, `src/state/campaign.rs`, `src/ui/help.rs`).
  Keep the golden tree exposed. Remove extra tab surrounds and open only the
  selected campaign notes or Help. Keep continue and new realm distinct. Check
  first founding and return.
