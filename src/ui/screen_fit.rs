//! Fit the council UI to the window while keeping small controls readable.

use macroquad::prelude::*;
use macroquad_toolkit::ui::VirtualUi;

pub(super) fn scale() -> f32 {
    fit_scale(screen_width(), screen_height())
}

pub(super) fn supports_play(width: f32, height: f32) -> bool {
    width >= super::MIN_PLAY_WIDTH && height >= super::MIN_PLAY_HEIGHT
}

fn fit_scale(width: f32, height: f32) -> f32 {
    if !supports_play(width, height) {
        return 1.0;
    }

    let full_hd = (width / 1920.0).min(height / 1080.0);
    let hd = (width / 1280.0).min(height / 720.0);
    // Let the compact layout take over before further shrinking tap targets.
    full_hd.max(1.0) * hd.clamp(0.85, 1.0)
}

pub(crate) fn screen_fit() -> VirtualUi {
    let width = screen_width().max(1.0);
    let height = screen_height().max(1.0);
    let scale = fit_scale(width, height);
    VirtualUi {
        logical_width: width / scale,
        logical_height: height / scale,
        scale,
        offset: Vec2::ZERO,
    }
}
