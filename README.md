# Realmseed

Realmseed is a fantasy realm-building game about founding a young kingdom in
Greenvale, a frontier of river valleys, forests, hills, old roads, independent
towns, rival clans, and dangerous wilderness.

You play as the Charter Council. You do not control individual villagers or
place buildings tile by tile. Your work is larger and messier: scout promising
sites, found settlements, build lifeline roads, answer crises, negotiate with
independent towns, contain a rival clan, and leave behind a chronicle that
remembers what the realm became.

## The Campaign

A prototype campaign lasts 20 years, played across 80 seasonal turns. Each
season gives the council a small number of actions, so every choice competes
with something else the realm needs.

You can collapse, barely survive, or build a lasting legacy. The ending is
shaped by what actually happened: settlements founded or lost, roads built,
famines answered, independent towns integrated, rival pressure contained, and
the ambition you chose for the realm.

## What You Do

- Scout unknown markers to reveal settlement sites, landmarks, passes, fords,
  roads, and hazards.
- Found camps that can grow into villages, towns, and eventually cities.
- Set settlement focus toward farming, logging, quarrying, trade, defence, or
  civic stability.
- Build and upgrade roads so food, trade, authority, and relief can reach the
  frontier.
- Watch for food shortages, isolation, unrest, road trouble, bandits, disasters,
  tax disputes, migration waves, and rival moves.
- Resolve event chains before warnings become active crises or collapse
  outcomes.
- Open trade with independent settlements, begin integration, or lose them to
  rival pressure.
- Declare a realm ambition such as a food-secure Breadbasket Charter, a
  roadbound Ash Road Compact, or a stable Civic Charter.
- Complete projects and unlock institutions that reduce repeated pressure.

## The World

The map has 6 regions, 30 important sites, and 50 authored route links. It
starts with 8 visible sites and a larger unknown frontier around them.

Sites matter more than individual terrain tiles. Terrain shapes risk and
opportunity, but the major decisions happen through settlements, routes,
regions, independent towns, rival pressure, and event markers.

## Pressure And Memory

Realmseed is built around consequences that connect.

Poor roads can isolate a settlement. Isolation can lower stability and loyalty.
Low loyalty can invite unrest or rival influence. Rival pressure can turn an
independent town away from the charter. A settlement that receives aid may
remember the council differently than one that was left hungry.

The chronicle records these moments as campaign history. It is not just a log:
it becomes the basis for the final legacy summary.

## Controls

- Click a solid marker to inspect a known site.
- Click a question marker, then use `Scout Selected Site` to reveal it.
- Use settlement and route buttons in the side panel to found, upgrade, set
  focus, build roads, trade, or begin integration.
- Use the persistent `Advance` button to move from season to season. `Space`
  remains available as a keyboard shortcut.
- Use the persistent `Chronicle` button to review campaign history.
- Use the persistent `Factions` button to open faction pressure, ambitions,
  projects, and institutions.
- Drag the map with a mouse or one finger; use the visible `+ / −` buttons to
  zoom. A two-finger pinch also zooms the map.
- Open the persistent `Pause` button to reach `Save`, `Load`, and the title
  screen. Keyboard shortcuts `S` and `L` remain available during play.

## Screen Brief And Supported Viewports

Normal play is an exploration and triage decision: choose which frontier site
or settlement deserves the next council action. The illustrated map is the
dominant focus; the selected-site inspector is the supporting decision area;
quiet utilities stay in the footer. The primary action is contextual to the
selected site, while `Advance Season` is separated as the season transition
and shows the remaining action budget beside it. The header reserves its
readouts for realm resources, population, and season; the named site leads
the inspector without repeated section headings. Panel boundaries and
action outlines provide grouping without inner decorative frames.

The Realm summary is available from the footer when realm-wide stability,
loyalty, supply, or danger needs review. Detailed seasonal results belong in
the Chronicle and report surfaces rather than permanently shrinking the map.
Event choices and campaign planning use focused overlays so their costs,
risks, and consequences can be compared before committing. Campaign planning
uses a shorter overlay with one title and its decision controls. Action review
shows a reason once; Help carries the confirmation instructions. Chronicle
paging appears only for multiple pages. The inspector keeps supply state and
counts of damaged or blocked routes visible; Routes & Supply owns route
decisions and Wardens, including sites without known routes. Current focus
appears once; Change Focus opens a comparison of yields, notes, and availability.
Got it dismisses first-use gestures and routine counsel for the current app
session; Help reopens controls and current guidance. Urgent counsel and action
blockers remain visible. Known-site Details holds flavour prose while terrain,
ownership, traits, and local needs stay in the inspector. Recent Actions and
Completed projects & institutions open paged records. Completed actions are
hidden only for their actual target, and locked choices still open review.
Event-specific causes and uncertainty remain beside choices; How events work
opens generic explanations from events or Help. The ending shows one score and
one set of legacy facts, with Restart and Title always reachable. Lost settlements and final-tier cities
retain their status without presenting an impossible upgrade.

The layout targets 1920×1080; startup requests that size. Windows may constrain
the decorated client to its work area. From
1280×720 through 1920×1080, each layout unit occupies one window pixel, giving
the map and inspector more room as the window grows. Above 1920×1080, the UI
scales proportionally to the limiting dimension. Below 1280×720, the UI scales
down to 85% and the layout can compact further to keep controls readable.
The minimum supported play area is landscape 800×560. The compact layout
keeps the map as the main surface and the site inspector at its right edge.
Canvases below either minimum dimension show an orientation and size message.
Mouse and keyboard shortcuts supplement the visible touch controls.

## Current Prototype

The current build focuses on a complete 20-year prototype campaign:

- 18 settlement-capable sites.
- 4 independent settlements.
- 8 landmark, resource, pass, ford, ruin, or hazard sites.
- 12 event families with opening, follow-up, and resolution events.
- 1 rival faction that claims sites, raids, influences settlements, pressures
  independents, fortifies, and contests roads.
- Wilderness pressure that rises or falls based on roads, patrols,
  fortification, and isolation.
- Endgame summaries built from the campaign's actual history.

## Design

`gdd.md` is the design document for the seed campaign. Remaining work is
tracked in `TODO.md`.
