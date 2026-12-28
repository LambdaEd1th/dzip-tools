//! Color roles and shared Material controls. All colors are opaque, including
//! containers: native and Web rendering do not depend on backdrop filters.
use crate::icons::IconName as I;
pub(crate) use crate::icons::icon;
use nsh_core::{
    element::{Spring, reduce_motion},
    prelude::*,
};

#[derive(Clone, Copy)]
pub(crate) struct Palette {
    pub dark: bool,
    pub page: u32,
    pub surface: u32,
    pub surface_solid: u32,
    pub soft_bg: u32,
    pub control: u32,
    pub line: u32,
    pub ink: u32,
    pub body: u32,
    pub muted: u32,
    pub soft: u32,
    pub accent: u32,
    pub on_accent: u32,
    pub accent_text: u32,
    pub tonal: u32,
    pub on_tonal: u32,
    pub mint: u32,
    pub on_mint: u32,
    pub amber: u32,
    pub on_amber: u32,
    pub danger: u32,
}

impl Palette {
    pub fn new(dark: bool) -> Self {
        let color = |light, night| if dark { night } else { light };
        Self {
            dark,
            page: color(0xf2f1fa, 0x131218),
            surface: color(0xffffff, 0x1e1d26),
            surface_solid: color(0xf8f7ff, 0x292731),
            soft_bg: color(0xf5f4fb, 0x282631),
            control: color(0xe9e7f4, 0x35323f),
            line: color(0xdcd9e7, 0x494652),
            ink: color(0x201e2c, 0xf1eefb),
            body: color(0x454253, 0xd5d1e3),
            muted: color(0x615e72, 0xbeb9ce),
            soft: color(0x726e82, 0xaaa5b9),
            accent: color(0x5b43d6, 0xc6baff),
            on_accent: color(0xffffff, 0x2a157f),
            accent_text: color(0x5238c2, 0xc9bfff),
            tonal: color(0xe7e1ff, 0x42348a),
            on_tonal: color(0x37248e, 0xe9e3ff),
            mint: color(0xc1f4e4, 0x164c40),
            on_mint: color(0x006451, 0x91ead0),
            amber: color(0xffe4af, 0x563c15),
            on_amber: color(0x80530a, 0xffda97),
            danger: color(0xb3261e, 0xffb4ab),
        }
    }
}

pub(crate) fn label(value: impl Into<SharedString>, size: f32, weight: u16, color: u32) -> Text {
    text(value.into())
        .text_size(px(size))
        .line_height(px((size * 1.33).round()))
        .font_weight(FontWeight(weight))
        .text_color(rgb(color))
        .min_w(px(0.))
}

pub(crate) fn card(p: Palette, radius: f32) -> View {
    view().min_w(px(0.)).rounded(px(radius)).bg(rgb(p.surface))
}

pub(crate) fn row() -> View {
    view().flex_row().items_center().min_w(px(0.))
}

pub(crate) fn expressive<T: Styled>(element: T) -> T {
    if reduce_motion() {
        element
    } else {
        element
            .transition_all()
            .ease_spring(Spring::from_stiffness(800.).damping_ratio(0.68))
    }
}

pub(crate) fn button(title: impl Into<SharedString>, action: impl Fn() + 'static) -> View {
    row()
        .justify_center()
        .cursor(Cursor::Pointer)
        .role(AccessibilityRole::Button)
        .label(title.into())
        .focus_visible(|s| {
            s.outline(px(3.))
                .outline_offset(px(2.))
                .outline_color(rgb(0x8873ef))
        })
        .active(|s| s.opacity(0.8))
        .on_press(action)
}

#[derive(Clone, Copy)]
pub(crate) enum Tone {
    Filled,
    Tonal,
    Quiet,
}

pub(crate) fn action(
    p: Palette,
    tone: Tone,
    title: String,
    symbol: I,
    go: impl Fn() + 'static,
) -> View {
    let (bg, fg, hover) = match tone {
        Tone::Filled => (
            p.accent,
            p.on_accent,
            if p.dark { 0xd6ceff } else { 0x4d34c1 },
        ),
        Tone::Tonal => (
            p.tonal,
            p.on_tonal,
            if p.dark { 0x544596 } else { 0xd9d0ff },
        ),
        Tone::Quiet => (p.soft_bg, p.body, p.control),
    };
    expressive(button(title.clone(), go))
        .min_h(px(46.))
        .rounded(px(25.))
        .px(px(18.))
        .gap(px(8.))
        .bg(rgb(bg))
        .hover(move |s| s.bg(rgb(hover)))
        .active(|s| s.rounded(px(12.)).scale(0.97))
        .child(icon(symbol, 20., fg))
        .child(label(title, 14., 600, fg).flex_shrink_1().text_center())
}

pub(crate) fn icon_button(p: Palette, title: String, symbol: I, go: impl Fn() + 'static) -> View {
    expressive(button(title, go))
        .w(px(44.))
        .h(px(44.))
        .flex_shrink_0()
        .rounded(px(22.))
        .hover(move |s| s.bg(rgb(p.control)))
        .active(move |s| s.bg(rgb(p.tonal)).rounded(px(12.)))
        .child(icon(symbol, 23., p.body))
}

pub(crate) fn emblem(symbol: I, size: f32, fg: u32, bg: u32) -> View {
    view()
        .w(px(size))
        .h(px(size))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(rgb(bg))
        .child(icon(symbol, size * 0.55, fg))
}

pub(crate) fn archive_art(p: Palette, width: f32) -> Svg {
    let source = include_str!("icons/archive.svg");
    let dark;
    let source = if p.dark {
        dark = source.replace("#eae5ff", "#383051");
        &dark
    } else {
        source
    };
    crate::icons::artwork(source, width, width * 260. / 420.)
}

pub(crate) fn file_emblem(p: Palette, symbol: I, size: f32) -> View {
    let (fg, bg) = match symbol {
        I::Folder => (p.on_amber, p.amber),
        I::Image | I::Music => (p.on_mint, p.mint),
        I::Binary => (p.on_tonal, p.tonal),
        _ => (p.accent_text, p.control),
    };
    emblem(symbol, size, fg, bg).rounded(px(size * 0.32))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(rgb: u32) -> f64 {
        let linear = |shift: u32| {
            let value = f64::from((rgb >> shift) & 255) / 255.;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(16) + 0.7152 * linear(8) + 0.0722 * linear(0)
    }

    #[test]
    fn both_schemes_keep_small_text_legible() {
        for dark in [false, true] {
            let p = Palette::new(dark);
            for (fg, bg) in [
                (p.on_accent, p.accent),
                (p.on_tonal, p.tonal),
                (p.on_mint, p.mint),
                (p.on_amber, p.amber),
                (p.body, p.control),
                (p.muted, p.page),
                (p.muted, p.surface),
                (p.muted, p.surface_solid),
                (p.muted, p.soft_bg),
                (p.muted, p.tonal),
                (p.accent_text, p.control),
                (p.ink, p.page),
            ] {
                let (a, b) = (luminance(fg), luminance(bg));
                let contrast = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                assert!(contrast >= 4.5, "#{fg:06x} on #{bg:06x}: {contrast:.2}:1");
            }
        }
    }
}
