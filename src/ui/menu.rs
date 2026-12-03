//! Title menu and the save-before-leaving prompt. Pause and settings are
//! the shared toolkit menu.

use super::{style, virtual_button, ExitWarningContext, MenuContext, UiAction};
use crate::data::GameData;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;

pub(super) fn draw_title_menu(ctx: MenuContext<'_>) -> Vec<UiAction> {
    let mut actions = Vec::new();
    let screen = Rect::new(0.0, 0.0, ctx.ui.logical_width, ctx.ui.logical_height);

    draw_title_background(screen, ctx.title_texture);
    draw_title_vignette(screen);

    let menu = menu_rect(screen);
    draw_menu_buttons(ctx.data, menu, ctx.pointer, ctx.save_exists, &mut actions);

    actions
}

pub(super) fn draw_exit_warning(ctx: ExitWarningContext<'_>) -> Vec<UiAction> {
    let mut actions = Vec::new();
    let screen = Rect::new(0.0, 0.0, ctx.ui.logical_width, ctx.ui.logical_height);
    draw_exit_warning_panel(ctx.data, screen, ctx.pointer, &mut actions);
    actions
}

fn draw_title_background(screen: Rect, texture: Option<&Texture2D>) {
    if let Some(texture) = texture {
        let tex_w = texture.width().max(1.0);
        let tex_h = texture.height().max(1.0);
        let screen_aspect = screen.w / screen.h.max(1.0);
        let tex_aspect = tex_w / tex_h;
        let source = if tex_aspect > screen_aspect {
            let crop_w = tex_h * screen_aspect;
            Rect::new((tex_w - crop_w) * 0.5, 0.0, crop_w, tex_h)
        } else {
            let crop_h = tex_w / screen_aspect.max(0.01);
            Rect::new(0.0, (tex_h - crop_h) * 0.5, tex_w, crop_h)
        };
        draw_texture_ex(
            texture,
            screen.x,
            screen.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(screen.w, screen.h)),
                source: Some(source),
                ..Default::default()
            },
        );
    } else {
        clear_background(style::INK);
    }
}

fn draw_title_vignette(screen: Rect) {
    draw_rectangle(
        screen.x,
        screen.y,
        screen.w,
        screen.h,
        Color::new(0.0, 0.0, 0.0, 0.32),
    );
    draw_rectangle(
        screen.x,
        screen.y,
        screen.w,
        screen.h,
        Color::new(0.012, 0.022, 0.020, 0.22),
    );
}

fn menu_rect(screen: Rect) -> Rect {
    let (button_h, gap) = menu_metrics(screen);
    let width = (screen.w * 0.42).clamp(300.0, 420.0);
    let height = button_h * 4.0 + gap * 3.0;
    let bottom_margin = (screen.h * 0.03).clamp(14.0, 32.0);
    Rect::new(
        screen.x + (screen.w - width) * 0.5,
        screen.bottom() - height - bottom_margin,
        width,
        height,
    )
}

fn menu_metrics(screen: Rect) -> (f32, f32) {
    if screen.h < 560.0 {
        (31.0, 5.0)
    } else {
        (42.0, 10.0)
    }
}

fn draw_menu_buttons(
    data: &GameData,
    rect: Rect,
    pointer: Pointer,
    save_exists: bool,
    actions: &mut Vec<UiAction>,
) {
    let button_h = if rect.h < 170.0 { 31.0 } else { 42.0 };
    let gap = if rect.h < 170.0 { 5.0 } else { 10.0 };
    let mut y = rect.y;
    if virtual_button(
        Rect::new(rect.x, y, rect.w, button_h),
        &data.text("ui.new_game"),
        true,
        ButtonTone::Primary,
        pointer,
    ) {
        actions.push(UiAction::NewGame);
    }
    y += button_h + gap;

    if virtual_button(
        Rect::new(rect.x, y, rect.w, button_h),
        &data.text("ui.continue"),
        save_exists,
        ButtonTone::Secondary,
        pointer,
    ) {
        actions.push(UiAction::ContinueGame);
    }
    y += button_h + gap;

    if virtual_button(
        Rect::new(rect.x, y, rect.w, button_h),
        &data.text("ui.settings"),
        true,
        ButtonTone::Secondary,
        pointer,
    ) {
        actions.push(UiAction::OpenSettings);
    }
    y += button_h + gap;

    if virtual_button(
        Rect::new(rect.x, y, rect.w, button_h),
        &data.text("ui.exit"),
        true,
        ButtonTone::Danger,
        pointer,
    ) {
        actions.push(UiAction::ExitGame);
    }
}

fn draw_exit_warning_panel(
    data: &GameData,
    screen: Rect,
    pointer: Pointer,
    actions: &mut Vec<UiAction>,
) {
    draw_rectangle(
        screen.x,
        screen.y,
        screen.w,
        screen.h,
        Color::new(0.0, 0.0, 0.0, 0.38),
    );

    let width = (screen.w * 0.44).clamp(390.0, 560.0);
    let rect = Rect::new(
        screen.x + (screen.w - width) * 0.5,
        screen.y + (screen.h - 246.0) * 0.5,
        width,
        246.0,
    );
    style::draw_panel(rect);

    draw_text_centered_in_box_ex(
        &data.text("ui.recent_save_needed"),
        rect.x + 22.0,
        rect.y + 20.0,
        rect.w - 44.0,
        34.0,
        TextStyle::new(24.0, style::TEXT_BRIGHT),
    );
    style::draw_divider(rect.x + 28.0, rect.y + 72.0, rect.w - 56.0);

    let body = data.text("ui.save_warning_title");
    draw_text_block(
        &body,
        rect.x + 34.0,
        rect.y + 98.0,
        rect.w - 68.0,
        56.0,
        16.0,
        4.0,
        style::TEXT,
    );

    let button_w = (rect.w - 88.0) / 3.0;
    let y = rect.bottom() - 62.0;
    if virtual_button(
        Rect::new(rect.x + 24.0, y, button_w, 40.0),
        &data.text("ui.save_first"),
        true,
        ButtonTone::Primary,
        pointer,
    ) {
        actions.push(UiAction::SaveAndConfirmPendingExit);
    }
    let anyway_label = data.text("ui.title_anyway");
    if virtual_button(
        Rect::new(rect.x + 34.0 + button_w, y, button_w, 40.0),
        &anyway_label,
        true,
        ButtonTone::Danger,
        pointer,
    ) {
        actions.push(UiAction::ConfirmPendingExit);
    }
    if virtual_button(
        Rect::new(rect.x + 44.0 + button_w * 2.0, y, button_w, 40.0),
        &data.text("ui.cancel"),
        true,
        ButtonTone::Secondary,
        pointer,
    ) {
        actions.push(UiAction::CancelPendingExit);
    }
}
