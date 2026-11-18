//! Apply the shared screen fit within Realmseed's supported play area.

use macroquad::prelude::*;
use macroquad_toolkit::ui::{ui_scale, ScreenFit, VirtualUi};

pub(super) fn scale() -> f32 {
    screen_fit().scale
}

pub(super) fn supports_play(width: f32, height: f32) -> bool {
    width >= super::MIN_PLAY_WIDTH && height >= super::MIN_PLAY_HEIGHT
}

pub(crate) fn screen_fit() -> VirtualUi {
    let width = screen_width().max(1.0);
    let height = screen_height().max(1.0);
    if supports_play(width, height) {
        ScreenFit::FULL_HD.for_window_size(vec2(width, height), ui_scale())
    } else {
        VirtualUi::from_responsive_screen_size(width, height, 1.0)
    }
}
