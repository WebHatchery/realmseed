//! Dispatch UI intents and gameplay commands.

use super::{Game, GameScreen};
use crate::state::GameSession;
use crate::ui::{FactionView, UiAction};
use macroquad_toolkit::menu;

impl Game {
    pub(super) fn apply_action(&mut self, action: UiAction) {
        match action {
            UiAction::OpenReading(view) => {
                self.reading = Some(view);
                self.reading_page = 0;
            }
            UiAction::CloseReading => {
                self.reading = None;
            }
            UiAction::ReadingPage(page) => {
                self.reading_page = page;
            }
            UiAction::DismissGuidance => {
                self.guidance_dismissed = true;
            }

            UiAction::ToggleFocusChoices => {
                self.show_focus_choices = !self.show_focus_choices;
            }
            UiAction::NewGame => {
                self.show_focus_choices = false;
                self.reading = None;
                self.session = GameSession::new(&self.data);
                self.show_chronicle = false;
                self.show_season_report = false;
                self.show_help = false;
                self.chronicle_page = 0;
                self.show_factions = false;
                self.show_realm_summary = false;
                self.show_frontier_details = false;
                self.action_review = None;
                self.screen = GameScreen::Playing;
                self.exit_warning = false;
                self.last_save_at = None;
                self.notifications.info(self.data.text("game.started"));
            }
            UiAction::ContinueGame => {
                if self.load_game() {
                    self.screen = GameScreen::Playing;
                    self.show_chronicle = false;
                    self.show_season_report = false;
                    self.show_help = false;
                    self.chronicle_page = 0;
                    self.show_factions = false;
                    self.show_realm_summary = false;
                    self.show_frontier_details = false;
                    self.action_review = None;
                    self.exit_warning = false;
                }
            }
            UiAction::OpenSettings => menu::open_settings(),
            UiAction::OpenPauseMenu => menu::open(),
            UiAction::ExitGame => menu::quit_game(),
            UiAction::ConfirmPendingExit => self.return_to_title(),
            UiAction::CancelPendingExit => {
                self.exit_warning = false;
            }
            UiAction::SaveAndConfirmPendingExit => {
                if self.save_game() {
                    self.return_to_title();
                }
            }
            UiAction::Save => {
                self.save_game();
            }
            UiAction::Load => {
                if self.load_game() && self.screen == GameScreen::Playing {
                    self.exit_warning = false;
                    self.show_chronicle = false;
                    self.show_season_report = false;
                    self.show_factions = false;
                    self.show_frontier_details = false;
                    self.action_review = None;
                }
            }
            UiAction::DeleteSave => self.delete_save(),
            UiAction::ToggleChronicle => {
                self.action_review = None;
                self.show_frontier_details = false;
                self.show_chronicle = !self.show_chronicle;
                if self.show_chronicle {
                    self.show_season_report = false;
                    self.chronicle_page = 0;
                    self.show_factions = false;
                    self.show_realm_summary = false;
                }
            }
            UiAction::ToggleSeasonReport => {
                self.action_review = None;
                self.show_season_report = !self.show_season_report;
                if self.show_season_report {
                    self.show_help = false;
                    self.show_chronicle = false;
                    self.show_factions = false;
                    self.show_realm_summary = false;
                    self.show_frontier_details = false;
                }
            }
            UiAction::ToggleHelp => {
                if self.show_help {
                    self.guidance_dismissed = true;
                }
                self.action_review = None;
                self.show_help = !self.show_help;
                if self.show_help {
                    self.show_chronicle = false;
                    self.show_season_report = false;
                    self.show_factions = false;
                    self.show_realm_summary = false;
                    self.show_frontier_details = false;
                }
            }
            UiAction::ChroniclePrevious => {
                self.chronicle_page = self.chronicle_page.saturating_sub(1);
            }
            UiAction::ChronicleNext => {
                let page_count = self.session.chronicle.len().div_ceil(5).max(1);
                self.chronicle_page = (self.chronicle_page + 1).min(page_count - 1);
            }
            UiAction::ToggleFactionPanel => {
                self.action_review = None;
                self.show_frontier_details = false;
                self.show_season_report = false;
                self.show_help = false;
                self.show_factions = !self.show_factions;
                if self.show_factions {
                    self.faction_view = FactionView::Pressure;
                    self.show_chronicle = false;
                    self.show_realm_summary = false;
                }
            }
            UiAction::SetFactionView(view) => {
                self.faction_view = view;
            }
            UiAction::ToggleRealmSummary => {
                self.action_review = None;
                self.show_frontier_details = false;
                self.show_season_report = false;
                self.show_help = false;
                self.show_realm_summary = !self.show_realm_summary;
                if self.show_realm_summary {
                    self.show_chronicle = false;
                    self.show_factions = false;
                }
            }
            UiAction::ToggleFrontierDetails => {
                self.action_review = None;
                self.show_frontier_details = !self.show_frontier_details;
                if self.show_frontier_details {
                    self.show_chronicle = false;
                    self.show_season_report = false;
                    self.show_factions = false;
                    self.show_realm_summary = false;
                }
            }
            UiAction::SetFrontierDetailsTab(tab) => {
                self.frontier_details_tab = tab;
            }
            UiAction::OpenActionReview(review) => {
                self.action_review = Some(review);
            }
            UiAction::ConfirmActionReview => {
                if let Some(review) = self.action_review.take() {
                    self.apply_gameplay_action(review.gameplay_action());
                }
            }
            UiAction::CancelActionReview => {
                self.action_review = None;
            }
            UiAction::EndgameNewGame => self.apply_action(UiAction::NewGame),
            UiAction::EndgameReturnToTitle => {
                self.show_chronicle = false;
                self.show_season_report = false;
                self.show_factions = false;
                self.show_realm_summary = false;
                self.show_frontier_details = false;
                self.action_review = None;
                self.exit_warning = false;
                self.screen = GameScreen::Title;
            }
            UiAction::SetMapOverlay(overlay) => {
                self.map_overlay = overlay;
            }
            UiAction::ZoomMapIn => self.zoom_map(1.16),
            UiAction::ZoomMapOut => self.zoom_map(0.86),
            action => self.apply_gameplay_action(action),
        }
    }

    fn apply_gameplay_action(&mut self, action: UiAction) {
        match action {
            UiAction::SelectSite(site_id) => self.select_site(site_id),
            UiAction::ScoutSelectedSite => {
                self.notify_success_with(|session, data| session.scout_selected_site(data))
            }
            UiAction::FoundCamp => {
                self.notify_success_with(|session, data| session.found_selected_camp(data))
            }
            UiAction::UpgradeSelectedSettlement => {
                self.notify_success_with(|session, data| session.upgrade_selected_settlement(data))
            }
            UiAction::SetSettlementFocus(focus_id) => self.notify_info_with(|session, data| {
                session.set_selected_settlement_focus(data, &focus_id)
            }),
            UiAction::BuildOrUpgradeRoute(route_id) => self.notify_success_with(|session, data| {
                session.build_or_upgrade_route(data, &route_id)
            }),
            UiAction::CompleteRegionalProject(region_id) => {
                self.notify_success_with(|session, data| {
                    session.complete_regional_project(data, &region_id)
                })
            }
            UiAction::ResolveEventChoice(choice_id) => self.notify_success_with(|session, data| {
                session.resolve_pending_event_choice(data, &choice_id)
            }),
            UiAction::DeferEvent => {
                self.notify_warning_with(|session, data| session.defer_pending_event(data))
            }
            UiAction::OpenIndependentTrade => self.notify_success_with(|session, data| {
                session.open_trade_with_selected_independent(data)
            }),
            UiAction::BeginIndependentIntegration => {
                self.notify_success_with(|session, data| session.begin_selected_integration(data))
            }
            UiAction::SelectAmbition(ambition_id) => self
                .notify_success_with(|session, data| session.select_ambition(data, &ambition_id)),
            UiAction::CompleteProject(project_id) => self
                .notify_success_with(|session, data| session.complete_project(data, &project_id)),
            UiAction::ActivateInstitution(institution_id) => {
                self.notify_success_with(|session, data| {
                    session.activate_institution(data, &institution_id)
                })
            }
            UiAction::AdvanceSeason => self.advance_season(),
            _ => unreachable!("non-gameplay action routed to gameplay handler"),
        }
    }

    /// What Escape closes this frame, if anything; otherwise it is left to
    /// open the shared menu.
    pub(super) fn escape_action(&self) -> Option<UiAction> {
        if self.exit_warning {
            Some(UiAction::CancelPendingExit)
        } else if self.reading.is_some() {
            Some(UiAction::CloseReading)
        } else if self.show_focus_choices {
            Some(UiAction::ToggleFocusChoices)
        } else if self.action_review.is_some() {
            Some(UiAction::CancelActionReview)
        } else if self.session.pending_event.is_some() || self.session.endgame_summary.is_some() {
            None
        } else if self.show_factions {
            Some(UiAction::ToggleFactionPanel)
        } else if self.show_chronicle {
            Some(UiAction::ToggleChronicle)
        } else if self.show_season_report {
            Some(UiAction::ToggleSeasonReport)
        } else if self.show_help {
            Some(UiAction::ToggleHelp)
        } else if self.show_realm_summary {
            Some(UiAction::ToggleRealmSummary)
        } else if self.show_frontier_details {
            Some(UiAction::ToggleFrontierDetails)
        } else {
            None
        }
    }
}
