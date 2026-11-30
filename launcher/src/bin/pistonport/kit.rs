//! The launcher's controls, built from the vendored Astryx (`astryx/`, never edited here).
//!
//! Screens use these and Astryx's components; only Astryx builds on Rune Kit. The look is
//! Astryx's Neutral preset in its dark mode.
use rune::{El, Icon, ScrollFade, ScrollSpec, TextEdit, Tx, col};

use crate::astryx::{self, ButtonVariant, ControlSize, IconButtonVariant, Kit, ScrollBar, ThemePreset};

pub use crate::astryx::Placement;

/// The launcher's theme: Astryx Neutral, dark.
pub fn theme() -> &'static Kit {
    astryx::kit(ThemePreset::Neutral, true)
}

/// A press handler a button may lack (then it is disabled).
pub type Handler<S> = Box<dyn Fn(&mut S, &mut Tx)>;
pub type Press<S> = Option<Handler<S>>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    Primary,
    Secondary,
    Ghost,
    Destructive,
}

/// Toolbar buttons are 36 points tall; regular ones, 32.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Size {
    Regular,
    Large,
}

/// An Astryx button; without `on_press` it is disabled.
#[allow(clippy::too_many_arguments)]
pub fn button<S: 'static>(
    k: &Kit,
    key: impl Into<String>,
    label: impl Into<String>,
    glyph: Option<&'static Icon>,
    variant: Variant,
    size: Size,
    disabled: bool,
    on_press: Press<S>,
) -> El {
    let mut button = astryx::Button::new(label)
        .variant(match variant {
            Variant::Primary => ButtonVariant::Submit,
            Variant::Secondary => ButtonVariant::Neutral,
            Variant::Ghost => ButtonVariant::GhostMuted,
            Variant::Destructive => ButtonVariant::Danger,
        })
        .disabled(disabled || on_press.is_none());
    if let Some(glyph) = glyph {
        button = button.icon(glyph);
    }
    if let Some(press) = on_press {
        button = button.on_press_tx(move |s: &mut S, tx| press(s, tx));
    }
    let button = match size {
        Size::Regular => button.action(),
        Size::Large => button.toolbar(),
    };
    button.build(k).key(key.into())
}

/// An Astryx icon button, ghost or neutral; `danger` reddens it on hover.
#[allow(clippy::too_many_arguments)]
pub fn icon_button<S: 'static>(
    k: &Kit,
    key: impl Into<String>,
    label: impl Into<String>,
    glyph: &'static Icon,
    neutral: bool,
    danger: bool,
    size: Size,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let label = label.into();
    let button = astryx::IconButton::new(glyph)
        .variant(if neutral { IconButtonVariant::Neutral } else { IconButtonVariant::GhostMuted })
        .control_size(match size {
            Size::Regular => ControlSize::Regular,
            Size::Large => ControlSize::Large,
        })
        .label(label.clone())
        .help(label)
        .on_press_tx(on_press);
    let button = if danger { button.danger() } else { button };
    button.build(k).key(key.into())
}

/// An Astryx select in the field look, its menu at least `min_menu_width` wide.
#[allow(clippy::too_many_arguments)]
pub fn select<S: 'static>(
    k: &Kit,
    key: &str,
    title: &str,
    current: &str,
    labels: &[String],
    width: f32,
    min_menu_width: f32,
    placement: Placement,
    disabled: bool,
    open: bool,
    on_toggle: impl Fn(&mut S) + 'static,
    on_close: impl Fn(&mut S) + 'static,
    on_choose: impl Fn(&mut S, &str, &mut Tx) + Clone + 'static,
    overlays: &mut Vec<El>,
) -> El {
    let first_overlay = overlays.len();
    let trigger = astryx::select(key, labels)
        .label(title)
        .current(Some(current))
        .width(width)
        .placement(placement)
        .disabled(disabled)
        .open(open)
        .on_toggle(on_toggle)
        .on_close(on_close)
        .on_choose(on_choose)
        .build(k, overlays);
    if let Some(menu) = overlays[first_overlay..].last_mut() {
        menu.set_min_w(min_menu_width);
    }
    trigger
}

/// An Astryx switch in a setting row (the row is the label).
pub fn switch<S: 'static>(
    k: &Kit,
    key: &str,
    label: &str,
    checked: bool,
    disabled: bool,
    on_toggle: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    astryx::Switch::new(key, label, checked).disabled(disabled).build_tx(k, on_toggle)
}

/// An Astryx text field filling its row.
#[allow(clippy::too_many_arguments)]
pub fn text_input<S: 'static>(
    k: &Kit,
    key: &str,
    value: &TextEdit,
    label: &str,
    placeholder: &str,
    disabled: bool,
    on_edit: impl Fn(&mut S) -> &mut TextEdit + 'static,
    on_change: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    astryx::TextInput::new(value)
        .width(None)
        .label(label)
        .placeholder(placeholder)
        .disabled(disabled)
        .on_edit(on_edit)
        .on_change(on_change)
        .build(k)
        .key(key.to_owned())
}

/// The Astryx spinner, for work without a known end.
pub fn loader(k: &Kit, key: &str, size: f32) -> El {
    astryx::Spinner::new().size(size).build(k).key(key.to_owned())
}

pub fn v_divider(k: &Kit) -> El {
    astryx::Divider::vertical().build(k)
}

/// The success status badge, for the save in use.
pub fn active_badge(k: &Kit, label: &str) -> El {
    astryx::status_badge(k, &astryx::icons::CHECK, label, Some(k.c.success))
}

/// A page's scrolling body, its edges fading, with the Astryx scroll thumb.
pub fn scroll_area(k: &Kit, key: &str, content: El) -> El {
    col()
        .key(key.to_owned())
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .scroll_fade(ScrollFade::feather(18.0).stops(&[(0.25, 0.16), (0.5, 0.5), (0.75, 0.84)]))
        .child(content)
        .scroll_bar_styled(astryx::scroll_bar_style(k))
}
