//! Color palettes — "Midnight" (default), "Graphite" and "Daylight".

use gpui::{Rgba, rgb};
use crate::model::Hand;

#[derive(Clone, Copy)]
pub struct Palette {
    pub is_light: bool,
    pub bg: u32,
    pub bg_deep: u32,
    pub panel: u32,
    pub panel_alt: u32,
    pub panel_hover: u32,
    pub border: u32,
    pub border_strong: u32,
    pub text: u32,
    pub text_muted: u32,
    pub text_dim: u32,
    pub accent: u32,
    pub accent_hover: u32,
    pub accent_soft: u32,
    pub left_hand: u32,
    pub left_hand_bright: u32,
    pub right_hand: u32,
    pub right_hand_bright: u32,
    pub success: u32,
    pub warning: u32,
    pub error: u32,
    pub gold: u32,
    pub playfield_top: u32,
    pub playfield_bottom: u32,
    pub white_key: u32,
    pub white_key_shade: u32,
    pub black_key: u32,
    pub black_key_light: u32,
    pub overlay: u32,
}

impl Palette {
    pub fn for_theme(theme: &str) -> Self {
        match theme {
            "graphite" => Self {
                is_light: false,
                bg: 0x101113,
                bg_deep: 0x0a0b0c,
                panel: 0x191b1e,
                panel_alt: 0x202327,
                panel_hover: 0x282c31,
                border: 0x2b2f35,
                border_strong: 0x3b4149,
                text: 0xf2f3f5,
                text_muted: 0xa6adb7,
                text_dim: 0x6c747f,
                accent: 0x60a5fa,
                accent_hover: 0x93c5fd,
                accent_soft: 0x1c2a3f,
                left_hand: 0x38bdf8,
                left_hand_bright: 0x7dd3fc,
                right_hand: 0x4ade80,
                right_hand_bright: 0x86efac,
                success: 0x4ade80,
                warning: 0xfbbf24,
                error: 0xf87171,
                gold: 0xfbbf24,
                playfield_top: 0x07080a,
                playfield_bottom: 0x101216,
                white_key: 0xf4f5f6,
                white_key_shade: 0xd9dde2,
                black_key: 0x15181c,
                black_key_light: 0x23272d,
                overlay: 0x050607,
            },
            "daylight" => Self {
                is_light: true,
                bg: 0xeef1f6,
                bg_deep: 0xe3e8f0,
                panel: 0xffffff,
                panel_alt: 0xf4f6fa,
                panel_hover: 0xe9edf4,
                border: 0xd9dfe9,
                border_strong: 0xc2cad8,
                text: 0x121827,
                text_muted: 0x5c687c,
                text_dim: 0x8a95a8,
                accent: 0x4f46e5,
                accent_hover: 0x6366f1,
                accent_soft: 0xe4e3fb,
                left_hand: 0x2563eb,
                left_hand_bright: 0x60a5fa,
                right_hand: 0x16a34a,
                right_hand_bright: 0x4ade80,
                success: 0x16a34a,
                warning: 0xd97706,
                error: 0xdc2626,
                gold: 0xe0a100,
                playfield_top: 0xe8edf5,
                playfield_bottom: 0xd4dcea,
                white_key: 0xffffff,
                white_key_shade: 0xe6eaf0,
                black_key: 0x1e2430,
                black_key_light: 0x323a4a,
                overlay: 0x0f172a,
            },
            _ => Self {
                is_light: false,
                bg: 0x0a0f1e,
                bg_deep: 0x060a15,
                panel: 0x111a30,
                panel_alt: 0x16223c,
                panel_hover: 0x1c2b4a,
                border: 0x233253,
                border_strong: 0x33466f,
                text: 0xf1f5ff,
                text_muted: 0xa8b5d1,
                text_dim: 0x6c7b99,
                accent: 0x7c7cff,
                accent_hover: 0x9a9aff,
                accent_soft: 0x1d2350,
                left_hand: 0x38bdf8,
                left_hand_bright: 0x7dd3fc,
                right_hand: 0x4ade80,
                right_hand_bright: 0x86efac,
                success: 0x4ade80,
                warning: 0xfbbf24,
                error: 0xf87171,
                gold: 0xfbbf24,
                playfield_top: 0x060a15,
                playfield_bottom: 0x0c1529,
                white_key: 0xf6f8fc,
                white_key_shade: 0xdce3ee,
                black_key: 0x101828,
                black_key_light: 0x202c44,
                overlay: 0x04070f,
            },
        }
    }

    pub fn hand_color(&self, hand: Hand) -> u32 {
        match hand {
            Hand::Left => self.left_hand,
            Hand::Right => self.right_hand,
        }
    }

    pub fn hand_bright(&self, hand: Hand) -> u32 {
        match hand {
            Hand::Left => self.left_hand_bright,
            Hand::Right => self.right_hand_bright,
        }
    }

    /// `(base, bright)` colors for a falling note. Notes above black keys are
    /// noticeably darker than notes above white keys so the two rows of keys read
    /// at a glance against both dark and light playfields.
    pub fn note_colors(&self, hand: Hand, black_key: bool) -> (u32, u32) {
        let base = self.hand_color(hand);
        let bright = self.hand_bright(hand);
        if black_key {
            (shade_hex(base, 0.42), shade_hex(bright, 0.50))
        } else {
            (base, bright)
        }
    }
}

/// Scale an RGB hex color's brightness, clamped to 8-bit channels.
pub fn shade_hex(hex: u32, factor: f32) -> u32 {
    let factor = factor.clamp(0.0, 1.0);
    let channel = |shift: u32| {
        let value = ((hex >> shift) & 0xff) as f32 * factor;
        (value.round() as u32).min(255)
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

pub fn c(hex: u32) -> Rgba {
    rgb(hex)
}

pub fn ca(hex: u32, alpha: f32) -> Rgba {
    rgb(hex).alpha(alpha.clamp(0.0, 1.0))
}

/// Gradients used for song cover artwork (top-left, bottom-right).
pub const ARTWORK_GRADIENTS: [((u32, u32), &str); 8] = [
    ((0x4f46e5, 0x9333ea), "Indigo"),
    ((0x0ea5e9, 0x2563eb), "Ocean"),
    ((0x10b981, 0x0d9488), "Emerald"),
    ((0xf59e0b, 0xea580c), "Sunset"),
    ((0xec4899, 0xbe185d), "Rose"),
    ((0x8b5cf6, 0xdb2777), "Orchid"),
    ((0x06b6d4, 0x3b82f6), "Lagoon"),
    ((0x84cc16, 0x16a34a), "Meadow"),
];

pub fn artwork_colors(seed: u64) -> (u32, u32) {
    let idx = (seed % ARTWORK_GRADIENTS.len() as u64) as usize;
    ARTWORK_GRADIENTS[idx].0
}

pub fn judge_color(judge: crate::game::Judge) -> u32 {
    use crate::game::Judge::*;
    match judge {
        Perfect => 0xfbbf24,
        Good => 0x4ade80,
        Ok => 0x60a5fa,
        Miss => 0xf87171,
        Wrong => 0xf87171,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(hex: u32) -> u32 {
        ((hex >> 16) & 0xff) * 299 + ((hex >> 8) & 0xff) * 587 + (hex & 0xff) * 114
    }

    #[test]
    fn note_colors_darken_black_keys() {
        for id in ["midnight", "graphite", "daylight"] {
            let pal = Palette::for_theme(id);
            for hand in [Hand::Left, Hand::Right] {
                let (white_base, white_bright) = pal.note_colors(hand, false);
                let (black_base, black_bright) = pal.note_colors(hand, true);
                assert!(luminance(black_base) < luminance(white_base));
                assert!(luminance(black_bright) < luminance(white_bright));
            }
        }
    }

    #[test]
    fn shade_hex_scales_channels_and_clamps() {
        assert_eq!(shade_hex(0x808080, 0.5), 0x404040);
        assert_eq!(shade_hex(0xffffff, 2.0), 0xffffff);
        assert_eq!(shade_hex(0x102030, 0.0), 0x000000);
    }
}
