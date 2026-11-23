//! High-level game loop, state transitions, and toolkit integration.

use crate::data::GameData;
use crate::state::{migrate_save_value, GameSession, SaveData};
use crate::ui::{
    self, ActionReview, ExitWarningTarget, FactionView, FrontierDetailsTab, MapOverlay,
    MapSpriteTextures, MenuContext, PauseMenuContext, UiAction, UiContext,
};
use macroquad::prelude::*;
use macroquad_toolkit::assets::AssetManager;
use macroquad_toolkit::camera::{Camera2D, Camera2DConfig, CameraBounds};
use macroquad_toolkit::events::EventBus;
use macroquad_toolkit::notifications::{
    draw_notification, NotificationManager, NotificationRenderConfig,
};
use macroquad_toolkit::persistence::{
    delete_slot, get_save_slots, load_from_slot_with_migration, save_to_slot_with_version,
    slot_exists,
};
use macroquad_toolkit::prelude::{dark, end_virtual_ui_frame, InputState, Pointer, TouchGesture};
use macroquad_toolkit::ui::{end_frame_neighbours, HoverTooltip, VirtualUi};

mod actions;
mod capture;
mod notifications;

pub struct Game {
    data: GameData,
    session: GameSession,
    assets: AssetManager,
    notifications: NotificationManager,
    camera: Camera2D,
    hover_tooltip: HoverTooltip,
    events: EventBus<UiAction>,
    save_exists: bool,
    save_slots: Vec<String>,
    show_chronicle: bool,
    show_season_report: bool,
    show_help: bool,
    show_focus_choices: bool,
    reading: Option<ui::ReadingView>,
    reading_page: usize,
    guidance_dismissed: bool,
    chronicle_page: usize,
    show_factions: bool,
    faction_view: FactionView,
    show_realm_summary: bool,
    show_frontier_details: bool,
    frontier_details_tab: FrontierDetailsTab,
    action_review: Option<ActionReview>,
    capture_sprite_showcase: bool,
    map_overlay: MapOverlay,
    screen: GameScreen,
    fullscreen: bool,
    pending_exit_warning: Option<ExitWarningTarget>,
    last_save_at: Option<f64>,
    touch_gesture: TouchGesture,
    touch_claimed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GameScreen {
    Title,
    Playing,
    PauseMenu,
    Settings(SettingsReturn),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsReturn {
    Title,
    PauseMenu,
}

const SAVE_WARNING_WINDOW_SECS: f64 = 60.0;

impl Game {
    pub fn analytics_playing(&self) -> bool {
        self.screen == GameScreen::Playing
    }

    pub async fn new() -> Self {
        let data = GameData::load().unwrap_or_else(|err| {
            panic!("Realmseed embedded data failed to load: {}", err);
        });

        let mut assets = AssetManager::new();
        let placeholder = Image::gen_image_color(16, 16, Color::new(0.75, 0.2, 0.8, 1.0));
        assets.set_placeholder_texture_direct(Texture2D::from_image(&placeholder));
        match assets.load_asset_pack("assets.zip").await {
            Ok(file_count) => println!("Realmseed asset pack loaded: {file_count} files"),
            Err(error) => eprintln!("Realmseed asset pack unavailable; using fallbacks: {error}"),
        }
        let loaded_textures = assets.load_texture_configs(&data.texture_manifest).await;
        if loaded_textures != data.texture_manifest.len() {
            eprintln!(
                "Realmseed loaded {loaded_textures}/{} configured textures; missing assets use the placeholder",
                data.texture_manifest.len()
            );
        }

        let notifications = NotificationManager::with_settings(1, 3.0);

        let session = GameSession::new(&data);
        let camera = Camera2D::with_config(
            vec2(0.0, 0.0),
            1.25,
            Camera2DConfig {
                mouse_drag_enabled: false,
                min_zoom: 0.80,
                max_zoom: 2.60,
                bounds: Some(CameraBounds::new(vec2(-520.0, -360.0), vec2(520.0, 360.0))),
                pan_speed: 240.0,
                ..Default::default()
            },
        );

        let mut game = Self {
            data,
            session,
            assets,
            notifications,
            camera,
            hover_tooltip: HoverTooltip::new(),
            events: EventBus::new(),
            save_exists: false,
            save_slots: Vec::new(),
            show_chronicle: false,
            show_season_report: false,
            show_help: false,
            show_focus_choices: false,
            reading: None,
            reading_page: 0,
            guidance_dismissed: false,
            chronicle_page: 0,
            show_factions: false,
            faction_view: FactionView::Pressure,
            show_realm_summary: false,
            show_frontier_details: false,
            frontier_details_tab: FrontierDetailsTab::Routes,
            action_review: None,
            capture_sprite_showcase: false,
            map_overlay: MapOverlay::Realm,
            screen: GameScreen::Title,
            fullscreen: false,
            pending_exit_warning: None,
            last_save_at: None,
            touch_gesture: TouchGesture::new(),
            touch_claimed: false,
        };
        game.refresh_save_state();
        game
    }

    /// Seed a specific scene for the screenshot harness.
    pub fn begin_capture_scene(&mut self, scene: &str) {
        capture::begin_capture_scene(self, scene);
    }

    pub fn frame(&mut self, dt: f32) {
        let viewport = ui::screen_fit();
        self.update(dt, &viewport);
        self.draw(&viewport);
    }

    fn update(&mut self, dt: f32, viewport: &VirtualUi) {
        self.notifications.update(dt);

        let input = InputState::capture();
        let touch_frame = self.touch_gesture.update();
        self.touch_claimed = touch_frame.claimed;

        match self.screen {
            GameScreen::Title => {
                if is_key_pressed(KeyCode::N) {
                    self.events.push(UiAction::NewGame);
                }
                if is_key_pressed(KeyCode::L) && self.save_exists {
                    self.events.push(UiAction::ContinueGame);
                }
            }
            GameScreen::Settings(_) => {
                if input.escape_pressed {
                    self.events.push(UiAction::CloseSettings);
                }
            }
            GameScreen::Playing => {
                let modal_open = self.session.pending_event.is_some()
                    || self.session.endgame_summary.is_some()
                    || self.show_chronicle
                    || self.show_season_report
                    || self.show_help
                    || self.show_focus_choices
                    || self.reading.is_some()
                    || self.show_factions
                    || self.show_realm_summary
                    || self.show_frontier_details
                    || self.action_review.is_some();
                if input.escape_pressed && self.reading.is_some() {
                    self.events.push(UiAction::CloseReading);
                } else if input.escape_pressed && self.show_focus_choices {
                    self.events.push(UiAction::ToggleFocusChoices);
                } else if input.escape_pressed && self.action_review.is_some() {
                    self.events.push(UiAction::CancelActionReview);
                } else if input.escape_pressed && self.session.pending_event.is_none() {
                    if self.session.endgame_summary.is_some() {
                        // The completed campaign keeps its visible recovery controls.
                    } else if self.show_factions {
                        self.events.push(UiAction::ToggleFactionPanel);
                    } else if self.show_chronicle {
                        self.events.push(UiAction::ToggleChronicle);
                    } else if self.show_season_report {
                        self.events.push(UiAction::ToggleSeasonReport);
                    } else if self.show_help {
                        self.events.push(UiAction::ToggleHelp);
                    } else if self.show_realm_summary {
                        self.events.push(UiAction::ToggleRealmSummary);
                    } else if self.show_frontier_details {
                        self.events.push(UiAction::ToggleFrontierDetails);
                    } else {
                        self.events.push(UiAction::OpenPauseMenu);
                    }
                } else if !modal_open {
                    if touch_frame.claimed {
                        self.pan_map(touch_frame.pan / viewport.scale);
                        if (touch_frame.scale - 1.0).abs() > f32::EPSILON {
                            self.zoom_map(touch_frame.scale);
                        }
                    } else if is_mouse_button_down(MouseButton::Right)
                        && !is_mouse_button_pressed(MouseButton::Right)
                    {
                        let logical_size = vec2(viewport.logical_width, viewport.logical_height);
                        self.pan_map(-mouse_delta_position() * logical_size * 0.5);
                    }
                    if input.space_pressed {
                        self.events.push(UiAction::AdvanceSeason);
                    }
                    if is_key_pressed(KeyCode::C) {
                        self.events.push(UiAction::ToggleChronicle);
                    }
                    if is_key_pressed(KeyCode::F) {
                        self.events.push(UiAction::ToggleFactionPanel);
                    }
                    if is_key_pressed(KeyCode::N) {
                        self.events.push(UiAction::NewGame);
                    }
                    if is_key_pressed(KeyCode::S) {
                        self.events.push(UiAction::Save);
                    }
                    if is_key_pressed(KeyCode::L) {
                        self.events.push(UiAction::Load);
                    }
                    if is_key_down(KeyCode::LeftShift) && is_key_pressed(KeyCode::Delete) {
                        self.events.push(UiAction::DeleteSave);
                    }
                    self.camera.update(dt, false);
                }
            }
            GameScreen::PauseMenu => {
                if input.escape_pressed {
                    if self.pending_exit_warning.is_some() {
                        self.events.push(UiAction::CancelPendingExit);
                    } else {
                        self.events.push(UiAction::ClosePauseMenu);
                    }
                }
            }
        }

        let actions: Vec<UiAction> = self.events.drain().collect();
        for action in actions {
            self.apply_action(action);
        }
    }

    fn draw(&mut self, virtual_ui: &VirtualUi) {
        clear_background(dark::BACKGROUND);
        virtual_ui.begin();
        let pointer = Pointer::read(|point| virtual_ui.screen_to_ui(point));
        let actions = match self.screen {
            GameScreen::Title => ui::draw_title_menu(MenuContext {
                data: &self.data,
                title_texture: self.assets.get_texture("title_image"),
                save_exists: self.save_exists,
                fullscreen: self.fullscreen,
                pointer,
                ui: virtual_ui,
            }),
            GameScreen::Settings(_) => ui::draw_settings_page(MenuContext {
                data: &self.data,
                title_texture: self.assets.get_texture("title_image"),
                save_exists: self.save_exists,
                fullscreen: self.fullscreen,
                pointer,
                ui: virtual_ui,
            }),
            GameScreen::Playing | GameScreen::PauseMenu => {
                let paused = matches!(self.screen, GameScreen::PauseMenu);
                let ctx = UiContext {
                    data: &self.data,
                    session: &self.session,
                    sprites: MapSpriteTextures {
                        capital: self.assets.get_texture("capital_keep"),
                        village: self.assets.get_texture("village_cluster"),
                        ruin: self.assets.get_texture("ruin_watchtower"),
                        resource: self.assets.get_texture("crystal_outcrop"),
                        grove: self.assets.get_texture("ancient_grove"),
                        bridge: self.assets.get_texture("river_bridge"),
                        gate: self.assets.get_texture("mountain_gate"),
                        waystone: self.assets.get_texture("road_waystone"),
                        shrine: self.assets.get_texture("marsh_shrine"),
                    },
                    camera_target: self.camera.target,
                    camera_zoom: self.camera.zoom,
                    sprite_showcase: self.capture_sprite_showcase,
                    map_overlay: self.map_overlay,
                    show_chronicle: self.show_chronicle,
                    show_season_report: self.show_season_report,
                    show_help: self.show_help,
                    show_focus_choices: self.show_focus_choices,
                    reading: self.reading,
                    reading_page: self.reading_page,
                    guidance_dismissed: self.guidance_dismissed,
                    chronicle_page: self.chronicle_page,
                    show_factions: self.show_factions,
                    faction_view: self.faction_view,
                    show_realm_summary: self.show_realm_summary,
                    show_frontier_details: self.show_frontier_details,
                    frontier_details_tab: self.frontier_details_tab,
                    action_review: self.action_review.as_ref(),
                    input_blocked: paused,
                    touch_claimed: self.touch_claimed,
                    pointer,
                    ui: virtual_ui,
                };

                let mut actions = ui::draw_game_ui(ctx, &mut self.hover_tooltip);
                if paused {
                    actions.extend(ui::draw_pause_menu(PauseMenuContext {
                        data: &self.data,
                        save_exists: self.save_exists,
                        pending_exit_warning: self.pending_exit_warning,
                        pointer,
                        ui: virtual_ui,
                    }));
                }
                actions
            }
        };
        self.draw_bottom_message(virtual_ui);
        end_virtual_ui_frame();
        end_frame_neighbours();

        for action in actions {
            self.events.push(action);
        }
    }

    fn draw_bottom_message(&self, viewport: &VirtualUi) {
        let Some(notification) = self.notifications.get_notifications().last() else {
            return;
        };
        let width = (viewport.logical_width - 32.0).clamp(300.0, 620.0);
        let config = NotificationRenderConfig {
            width,
            row_height: 40.0,
            padding: 10.0,
            font_size: 15.0,
            background: Color::new(0.02, 0.03, 0.028, 0.92),
            border_alpha: 0.82,
            ..Default::default()
        };
        draw_notification(
            notification,
            (viewport.logical_width - width) * 0.5,
            viewport.logical_height - 58.0,
            &config,
        );
    }

    fn select_site(&mut self, site_id: String) {
        if self.session.select_site(&self.data, &site_id) {
            if let Some(site) = self.data.site(&site_id) {
                self.notifications.info(
                    self.data
                        .text_with("game.selected", &[("{site}", &site.name)]),
                );
            }
        }
    }

    fn advance_season(&mut self) {
        let report = self.session.advance_season(&self.data);
        notifications::notify_season_result(self, &report);
        if report.campaign_finished {
            self.notifications
                .success(self.data.text("game.campaign_complete"));
        }
    }

    fn notify_success_result(&mut self, result: Result<String, String>) {
        match result {
            Ok(message) => self.notifications.success(message),
            Err(reason) => self.notifications.warning(reason),
        }
    }

    fn notify_success_with<F>(&mut self, action: F)
    where
        F: FnOnce(&mut GameSession, &GameData) -> Result<String, String>,
    {
        let result = action(&mut self.session, &self.data);
        self.notify_success_result(result);
    }

    fn notify_info_result(&mut self, result: Result<String, String>) {
        match result {
            Ok(message) => self.notifications.info(message),
            Err(reason) => self.notifications.warning(reason),
        }
    }

    fn notify_info_with<F>(&mut self, action: F)
    where
        F: FnOnce(&mut GameSession, &GameData) -> Result<String, String>,
    {
        let result = action(&mut self.session, &self.data);
        self.notify_info_result(result);
    }

    fn notify_warning_result(&mut self, result: Result<String, String>) {
        match result {
            Ok(message) | Err(message) => self.notifications.warning(message),
        }
    }

    fn notify_warning_with<F>(&mut self, action: F)
    where
        F: FnOnce(&mut GameSession, &GameData) -> Result<String, String>,
    {
        let result = action(&mut self.session, &self.data);
        self.notify_warning_result(result);
    }

    fn pan_map(&mut self, delta: Vec2) {
        self.camera.pan(-delta / (self.camera.zoom * 0.92));
    }

    fn zoom_map(&mut self, factor: f32) {
        self.camera.zoom = (self.camera.zoom * factor)
            .clamp(self.camera.config.min_zoom, self.camera.config.max_zoom);
    }

    fn save_game(&mut self) -> bool {
        let save = self.session.to_save(&self.data.config.version);
        match save_to_slot_with_version(
            &self.data.config.game_name,
            &self.data.config.save_slot,
            &save,
            &self.data.config.version,
        ) {
            Ok(()) => {
                self.notifications.success(self.data.text("game.saved"));
                self.last_save_at = Some(get_time());
                self.refresh_save_state();
                true
            }
            Err(err) => {
                self.notifications.danger(
                    self.data
                        .text_with("game.save_failed", &[("{error}", &err)]),
                );
                false
            }
        }
    }

    fn load_game(&mut self) -> bool {
        let loaded: Result<SaveData, String> = load_from_slot_with_migration(
            &self.data.config.game_name,
            &self.data.config.save_slot,
            &self.data.config.version,
            |version, value| migrate_save_value(version, value, &self.data),
        );

        match loaded {
            Ok(save) => {
                self.session = GameSession::from_save(save, &self.data);
                self.notifications.success(self.data.text("game.loaded"));
                self.last_save_at = Some(get_time());
                self.refresh_save_state();
                true
            }
            Err(err) => {
                self.notifications.warning(
                    self.data
                        .text_with("game.load_failed", &[("{error}", &err)]),
                );
                false
            }
        }
    }

    fn delete_save(&mut self) {
        match delete_slot(&self.data.config.game_name, &self.data.config.save_slot) {
            Ok(()) => {
                self.notifications.info(self.data.text("game.deleted"));
                self.last_save_at = None;
                self.refresh_save_state();
            }
            Err(err) => self.notifications.danger(
                self.data
                    .text_with("game.delete_failed", &[("{error}", &err)]),
            ),
        }
    }

    fn refresh_save_state(&mut self) {
        self.save_exists = slot_exists(&self.data.config.game_name, &self.data.config.save_slot);
        self.save_slots = get_save_slots(&self.data.config.game_name);
    }

    fn request_guarded_exit(&mut self, target: ExitWarningTarget) {
        if self.has_recent_save() {
            self.complete_exit_target(target);
        } else {
            self.pending_exit_warning = Some(target);
            self.screen = GameScreen::PauseMenu;
        }
    }

    fn has_recent_save(&self) -> bool {
        self.last_save_at
            .map(|saved_at| get_time() - saved_at <= SAVE_WARNING_WINDOW_SECS)
            .unwrap_or(false)
    }

    fn complete_pending_exit(&mut self) {
        if let Some(target) = self.pending_exit_warning.take() {
            self.complete_exit_target(target);
        }
    }

    fn complete_exit_target(&mut self, target: ExitWarningTarget) {
        self.pending_exit_warning = None;
        match target {
            ExitWarningTarget::Title => {
                self.show_chronicle = false;
                self.show_factions = false;
                self.screen = GameScreen::Title;
            }
            ExitWarningTarget::ExitGame => {
                macroquad::miniquad::window::request_quit();
            }
        }
    }
}
