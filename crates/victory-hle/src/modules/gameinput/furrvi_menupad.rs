//! FurrVI menu bridge: DualSense bits → Viper, and mute pad→game while the menu is open.

use super::{A, B, DOWN, LEFT, RIGHT, UP, PadState};

use std::path::PathBuf;
use std::sync::OnceLock;

/// `<game folder>\shvi\<name>`: the game folder the launch script names in `VICTORY_GAME_DIR`
/// (it was a fixed path on one PC until 2026-11-29; the public builds run anyone's game folder).
fn shvi_file(name: &str) -> Option<PathBuf> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| std::env::var_os("VICTORY_GAME_DIR").filter(|v| !v.is_empty()).map(|d| PathBuf::from(d).join("shvi")))
        .as_ref()
        .map(|d| d.join(name))
}

/// Bit0=Up Bit1=Down Bit2=A/Cross Bit3=B/Circle — same as Viper `pad::read_shvi_menupad`.
pub(super) fn publish(buttons: u32) {
    let mut bits = 0u8;
    if buttons & UP != 0 {
        bits |= 0x01;
    }
    if buttons & DOWN != 0 {
        bits |= 0x02;
    }
    if buttons & A != 0 {
        bits |= 0x04;
    }
    if buttons & B != 0 {
        bits |= 0x08;
    }
    if let Some(p) = shvi_file("menupad.bin") {
        let _ = std::fs::write(p, [bits]);
    }
}

/// Viper writes `1` while F4 menu is open, `0` when closed.
pub(super) fn locked() -> bool {
    shvi_file("menulock.bin")
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| b.first().copied())
        .is_some_and(|b| b != 0)
}

/// Zero everything the title would act on (buttons + sticks + triggers).
pub(super) fn mute(pad: &mut PadState) {
    *pad = PadState::default();
}

/// Face + D-pad only (keep sticks if we ever want look while menuing — currently full mute).
#[allow(dead_code)]
pub(super) fn mute_face_dpad(pad: &mut PadState) {
    pad.buttons &= !(UP | DOWN | LEFT | RIGHT | A | B);
}
