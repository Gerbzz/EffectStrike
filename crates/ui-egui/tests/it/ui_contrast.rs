//! Colour contrast of the theme tokens (docs/gaps.md gap 25), separate from the AccessKit audit:
//! the WCAG 2 contrast ratio of the text, accent and focus colours against the backgrounds they
//! are drawn on, for every theme. Text needs 4.5:1, the focus ring and control borders 3:1.
//!
//! Pairs that fall short today are listed in [`KNOWN_BELOW`] with the ratio measured when this was
//! written. The list is a ratchet: a pair must not get worse, and a pair that reaches its target
//! must leave the list. This checks the tokens, not what a panel really draws with them (text on
//! a label colour, an image, a disabled control) and not colour-blindness.

use effectcraft_ui_egui::theme::{ThemeKind, Tokens};
use egui::Color32;

/// WCAG 2 relative luminance of an sRGB colour.
fn luminance(c: Color32) -> f64 {
    let lin = |v: u8| {
        let v = f64::from(v) / 255.0;
        if v <= 0.039_28 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// WCAG 2 contrast ratio of two opaque colours.
fn ratio(a: Color32, b: Color32) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// (name, foreground, background, minimum ratio)
fn pairs(t: &Tokens) -> Vec<(&'static str, Color32, Color32, f64)> {
    vec![
        ("text on panel", t.text, t.panel_bg, 4.5),
        ("text on field", t.text, t.field_bg, 4.5),
        ("text on selected row", t.text, t.row_selected, 4.5),
        ("text on row", t.text, t.row, 4.5),
        ("dim text on panel", t.text_dim, t.panel_bg, 4.5),
        ("faint text on panel", t.text_faint, t.panel_bg, 4.5),
        ("active tab text on panel", t.tab_text_active, t.panel_bg, 4.5),
        ("tab text on header", t.tab_text, t.header_bg, 4.5),
        ("hot text on panel", t.hot_text, t.panel_bg, 4.5),
        ("on_accent on accent (primary button)", t.on_accent, t.accent, 4.5),
        ("on_accent on accent_hover", t.on_accent, t.accent_hover, 4.5),
        ("on_accent on accent_pressed", t.on_accent, t.accent_pressed, 4.5),
        ("on_danger on danger (destructive)", t.on_danger, t.danger, 4.5),
        ("danger text on panel", t.danger, t.panel_bg, 4.5),
        ("warning text on panel", t.warning, t.panel_bg, 4.5),
        ("accent (focus ring) on panel", t.accent, t.panel_bg, 3.0),
        ("focus colour on panel", t.focus, t.panel_bg, 3.0),
        ("field border on panel", t.field_border, t.panel_bg, 3.0),
        ("icon on panel", t.icon, t.panel_bg, 3.0),
    ]
}

/// (theme, pair, ratio measured when written). Ratchet: never below the number; remove the entry
/// when the pair reaches its target. Every pair across Dark, Darker, and Light now clears WCAG AA.
const KNOWN_BELOW: &[(&str, &str, f64)] = &[];

#[test]
fn print_and_hold_the_theme_contrast() {
    let mut failures = vec![];
    for kind in [ThemeKind::Dark, ThemeKind::Darker, ThemeKind::Light] {
        let t = Tokens::for_kind(kind);
        for (name, fg, bg, min) in pairs(&t) {
            let r = ratio(fg, bg);
            let known = KNOWN_BELOW.iter().find(|(k, n, _)| *k == kind.name() && *n == name);
            println!("{:<7} {name:<36} {r:>5.2}:1 (needs {min})", kind.name());
            match known {
                Some((_, _, floor)) => {
                    if r + 0.005 < *floor {
                        failures.push(format!("{} / {name}: {r:.2}:1 is worse than the known {floor:.2}:1", kind.name()));
                    }
                    if r >= min {
                        failures.push(format!("{} / {name}: {r:.2}:1 now reaches {min}:1; remove it from KNOWN_BELOW", kind.name()));
                    }
                }
                None if r < min => failures.push(format!("{} / {name}: {r:.2}:1 is below {min}:1", kind.name())),
                None => {}
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn spotify_dark_surfaces_are_pure_neutral_with_strike_orange_accent() {
    for kind in [ThemeKind::Dark, ThemeKind::Darker] {
        let t = Tokens::for_kind(kind);
        assert_eq!(t.accent, Color32::from_rgb(0xf9, 0x73, 0x16), "{kind:?}: accent must be PWDS Strike Orange");
        assert_eq!(t.accent_hover, Color32::from_rgb(0xfb, 0x92, 0x3c), "{kind:?}: accent_hover");
        assert_eq!(t.accent_pressed, Color32::from_rgb(0xea, 0x58, 0x0c), "{kind:?}: accent_pressed");
        assert_eq!(t.on_accent, Color32::BLACK, "{kind:?}: text on Strike Orange must be pure black (WCAG AAA)");
        for (name, c) in [
            ("app_bg", t.app_bg),
            ("header_bg", t.header_bg),
            ("panel_bg", t.panel_bg),
            ("hover", t.hover),
            ("pressed", t.pressed),
            ("field_bg", t.field_bg),
            ("field_border", t.field_border),
            ("separator", t.separator),
            ("row", t.row),
            ("row_alt", t.row_alt),
            ("tl_bg", t.tl_bg),
            ("tl_ruler_bg", t.tl_ruler_bg),
            ("pasteboard", t.pasteboard),
            ("fx_header", t.fx_header),
            ("switch_well", t.switch_well),
            ("text", t.text),
            ("text_dim", t.text_dim),
            ("text_faint", t.text_faint),
        ] {
            assert!(
                c.r() == c.g() && c.g() == c.b(),
                "{kind:?} / {name} = #{:02x}{:02x}{:02x} must be pure neutral charcoal (R == G == B)",
                c.r(),
                c.g(),
                c.b()
            );
        }
    }
}

#[test]
fn text_cursor_uses_strike_orange_not_default_baby_blue() {
    let egui_default_blue = Color32::from_rgb(192, 222, 255);
    for kind in [ThemeKind::Dark, ThemeKind::Darker, ThemeKind::Light] {
        let ctx = egui::Context::default();
        let t = Tokens::for_kind(kind);
        effectcraft_ui_egui::theme::apply_visuals(&ctx, &t);
        for egui_theme in [egui::Theme::Dark, egui::Theme::Light] {
            let cursor = ctx.style_of(egui_theme).visuals.text_cursor.stroke.color;
            assert_eq!(cursor, t.accent, "{kind:?}/{egui_theme:?}: text_cursor must use Strike Orange accent, not egui default");
            assert_ne!(cursor, egui_default_blue, "{kind:?}/{egui_theme:?}: egui baby-blue #C0DEFF caret must never appear");
        }
    }
}

#[test]
fn shortcut_editor_scope_colors_clear_wcag_aa_with_strike_orange() {
    let legacy_purple = Color32::from_rgb(0x8e, 0x6c, 0xe8);
    for kind in [ThemeKind::Dark, ThemeKind::Darker, ThemeKind::Light] {
        let t = Tokens::for_kind(kind);
        let sc = effectcraft_ui_egui::panels::shortcut_editor::scope_colors(&t);
        assert_eq!(sc.app_fill, t.accent, "{kind:?}: Application-wide shortcut keys must use Strike Orange");
        assert_eq!(sc.app_ink, t.on_accent, "{kind:?}: Application-wide shortcut keycap ink must use on_accent");
        assert_ne!(sc.app_fill, legacy_purple, "{kind:?}: legacy purple #8E6CE8 must never appear");
        assert!(ratio(sc.app_ink, sc.app_fill) >= 4.5, "{kind:?}: app keycap contrast {:.2}:1 < 4.5", ratio(sc.app_ink, sc.app_fill));
        assert!(ratio(sc.panel_ink, sc.panel_fill) >= 4.5, "{kind:?}: panel keycap contrast {:.2}:1 < 4.5", ratio(sc.panel_ink, sc.panel_fill));
        for (row_name, bg) in [("row", t.row), ("row_alt", t.row_alt), ("row_selected", t.row_selected)] {
            assert!(
                ratio(sc.app_text, bg) >= 4.5,
                "{kind:?}: app shortcut text on {row_name} {:.2}:1 < 4.5",
                ratio(sc.app_text, bg)
            );
            assert!(
                ratio(sc.panel_text, bg) >= 4.5,
                "{kind:?}: panel shortcut text on {row_name} {:.2}:1 < 4.5",
                ratio(sc.panel_text, bg)
            );
        }
    }
}
