//! Deterministic scene setup for visual verification captures.

use super::{Game, GameScreen};
use crate::state::{ChronicleEntry, GameSession, Season, SiteKnowledge};
use crate::ui::{ActionReview, FactionView};

pub(super) fn begin_capture_scene(game: &mut Game, scene: &str) {
    game.capture_sprite_showcase = scene == "sprite_showcase";
    game.show_chronicle = false;
    game.show_season_report = false;
    game.show_help = false;
    game.show_focus_choices = false;
    game.reading = None;
    game.reading_page = 0;
    game.guidance_dismissed = false;
    game.chronicle_page = 0;
    game.show_factions = false;
    game.faction_view = FactionView::Pressure;
    game.show_realm_summary = false;
    game.show_frontier_details = false;
    game.action_review = None;
    let scene = scene.strip_prefix("minimum_").unwrap_or(scene);
    match scene {
        "title" | "menu" => {
            game.screen = GameScreen::Title;
        }
        "pause" => {
            game.session = GameSession::new(&game.data);
            game.screen = GameScreen::Playing;
            macroquad_toolkit::menu::open();
        }
        "settings" => {
            game.screen = GameScreen::Title;
            macroquad_toolkit::menu::open_settings();
        }
        "in_game_settings" => {
            game.session = GameSession::new(&game.data);
            game.screen = GameScreen::Playing;
            macroquad_toolkit::menu::open_settings();
        }
        "sprite_showcase" => {
            game.session = GameSession::new(&game.data);
            let showcase_sites = [
                "charter_hall",
                "lowmeadow",
                "crown_ruins",
                "ironroot_grove",
                "redford_crossing",
                "northwatch_gate",
                "amber_quarry",
                "dusk_mire",
                "saltwind_rocks",
                "seagate",
            ];
            for state in &mut game.session.site_states {
                if showcase_sites.contains(&state.site_id.as_str()) {
                    state.knowledge = SiteKnowledge::Known;
                }
            }
            game.screen = GameScreen::Playing;
        }
        "realm_summary" => {
            game.session = GameSession::new(&game.data);
            game.show_realm_summary = true;
            game.screen = GameScreen::Playing;
        }
        "season_report" => {
            game.session = GameSession::new(&game.data);
            game.session.advance_season(&game.data);
            game.screen = GameScreen::Playing;
        }
        "report" => {
            game.session = GameSession::new(&game.data);
            game.session.advance_season(&game.data);
            game.session.pending_event = None;
            game.show_season_report = true;
            game.screen = GameScreen::Playing;
        }
        "chronicle_single" => {
            game.session = GameSession::new(&game.data);
            game.show_chronicle = true;
            game.screen = GameScreen::Playing;
        }
        "lost_settlement" | "city_settlement" => {
            game.session = GameSession::new(&game.data);
            if let Some(settlement) = game.session.settlements.first_mut() {
                if scene == "lost_settlement" {
                    settlement.status = crate::state::SettlementStatus::Lost;
                } else {
                    settlement.tier = crate::data::SettlementTier::City;
                }
            }
            game.screen = GameScreen::Playing;
        }
        "rumored_site" => {
            game.session = GameSession::new(&game.data);
            game.session.select_site(&game.data, "lowmeadow");
            game.screen = GameScreen::Playing;
        }
        "chronicle_dense" => {
            game.session = GameSession::new(&game.data);
            for index in 0..12 {
                game.session.chronicle.push(ChronicleEntry {
                    year: 1 + (index / 4) as u32,
                    season: match index % 4 {
                        0 => Season::Spring,
                        1 => Season::Summer,
                        2 => Season::Autumn,
                        _ => Season::Winter,
                    },
                    title: format!("Frontier memory {}", index + 1),
                    body: "A recorded decision remains available from the full chronicle."
                        .to_owned(),
                    site_id: (index % 3 == 0).then(|| "charter_hall".to_owned()),
                    importance: "major".to_owned(),
                    tag: if index % 3 == 0 {
                        "crisis".to_owned()
                    } else {
                        "memory".to_owned()
                    },
                });
            }
            game.show_chronicle = true;
            game.screen = GameScreen::Playing;
        }
        "faction_pressure" => {
            game.session = GameSession::new(&game.data);
            game.show_factions = true;
            game.faction_view = FactionView::Pressure;
            game.screen = GameScreen::Playing;
        }
        "campaign_view" => {
            game.session = GameSession::new(&game.data);
            game.show_factions = true;
            game.faction_view = FactionView::Campaign;
            game.screen = GameScreen::Playing;
        }
        "details" | "guidance_dismissed" | "ending" | "event" | "event_details" | "history"
        | "completed" | "completed_campaign" => {
            game.session = GameSession::new(&game.data);
            game.screen = GameScreen::Playing;
            match scene {
                "details" => game.reading = Some(crate::ui::ReadingView::Site),
                "guidance_dismissed" => game.guidance_dismissed = true,
                "event" | "event_details" => {
                    let _ = game.session.force_next_event(&game.data);
                    if scene == "event_details" {
                        game.reading = Some(crate::ui::ReadingView::Events);
                    }
                }
                "ending" => {
                    for _ in 0..game.data.campaign_balance.campaign_turns {
                        game.session.pending_event = None;
                        game.session.advance_season(&game.data);
                    }
                }
                "history" => {
                    game.session.advance_season(&game.data);
                    game.session.pending_event = None;
                    game.show_factions = true;
                    game.reading = Some(crate::ui::ReadingView::History);
                }
                "completed" | "completed_campaign" => {
                    game.session.settlements[0].stored = crate::data::ResourceStock {
                        food: 1000,
                        timber: 1000,
                        stone: 1000,
                        wealth: 1000,
                    };
                    let projects: Vec<_> = game
                        .data
                        .campaign_balance
                        .projects
                        .iter()
                        .map(|p| p.id.clone())
                        .collect();
                    for id in projects {
                        game.session.council_actions_remaining = 3;
                        game.session
                            .complete_project(&game.data, &id)
                            .expect("capture project");
                    }
                    game.show_factions = true;
                    game.faction_view = FactionView::Campaign;
                    if scene == "completed" {
                        game.reading = Some(crate::ui::ReadingView::Completed);
                    }
                }
                _ => {}
            }
        }
        "focus_choices" => {
            game.session = GameSession::new(&game.data);
            game.show_focus_choices = true;
            game.screen = GameScreen::Playing;
        }
        "help" => {
            game.session = GameSession::new(&game.data);
            game.show_help = true;
            game.screen = GameScreen::Playing;
        }
        "action_review" => {
            game.session = GameSession::new(&game.data);
            for state in &mut game.session.site_states {
                if state.site_id == "lowmeadow" {
                    state.knowledge = SiteKnowledge::Known;
                }
            }
            game.session.select_site(&game.data, "lowmeadow");
            game.action_review = Some(ActionReview::FoundCamp);
            game.screen = GameScreen::Playing;
        }
        "blocked_review" | "blocked_action_review" => {
            game.session = GameSession::new(&game.data);
            game.session.select_site(&game.data, "charter_hall");
            game.action_review = Some(ActionReview::UpgradeSettlement);
            game.screen = GameScreen::Playing;
        }
        "route_warning" | "frontier_routes" => {
            game.session = GameSession::new(&game.data);
            let known_sites = [
                "lowmeadow",
                "redfield",
                "willowbend",
                "greenford",
                "redford_crossing",
            ];
            for state in &mut game.session.site_states {
                if known_sites.contains(&state.site_id.as_str()) {
                    state.knowledge = SiteKnowledge::Known;
                }
            }
            game.session.refresh_route_knowledge();
            game.session.select_site(&game.data, "charter_hall");
            game.show_frontier_details = scene == "frontier_routes";
            if scene == "route_warning" {
                for route in &mut game.session.routes {
                    if route.known {
                        route.condition = crate::state::RouteCondition::Blocked;
                    }
                }
            }
            game.frontier_details_tab = crate::ui::FrontierDetailsTab::Routes;
            game.screen = GameScreen::Playing;
        }
        "frontier_issues" => {
            game.session = GameSession::new(&game.data);
            game.session.select_site(&game.data, "charter_hall");
            let _ = game.session.force_next_event(&game.data);
            game.session.pending_event = None;
            game.show_frontier_details = true;
            game.frontier_details_tab = crate::ui::FrontierDetailsTab::Issues;
            game.screen = GameScreen::Playing;
        }
        _ => {
            // Default: gameplay. Start a fresh campaign so this works on a
            // fresh save with no prior state.
            game.session = GameSession::new(&game.data);
            game.screen = GameScreen::Playing;
        }
    }
}
