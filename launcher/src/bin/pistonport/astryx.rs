//! Astryx Neutral Dark design-token wrapper around `rune-kit`.
//!
//! Every `rune-kit` component used by the launcher is constructed through this module so the
//! entire UI shares a single Astryx Neutral Dark palette, corner radii, and interaction styling.

use std::ops::Deref;

use rune::{Color, El, Icon, ScrollFade, ScrollSpec, TextStyle, Tx, col, icon, row, text};
use rune_kit::{
    Button, ButtonVariant, BySize, ControlSize, Divider, IconButton, IconButtonVariant, Kit,
    Loader, ScrollBar, Select, SelectAppearance, State, StateColors, Switch, SwitchLook,
    SwitchMetrics, TextInput, ToastRegion,
};

pub use rune_kit::Placement;

use crate::icons;

/// Astryx Neutral Dark theme wrapping `rune_kit::Kit`.
pub struct Theme {
    kit: Kit,
    pub danger_solid: Color,
    pub danger_hover: Color,
    pub danger_press: Color,
}

fn rgba(hex: u32) -> Color {
    let r = ((hex >> 24) & 0xff) as u8;
    let g = ((hex >> 16) & 0xff) as u8;
    let b = ((hex >> 8) & 0xff) as u8;
    let a = (hex & 0xff) as f32 / 255.0;
    let rgb = format!("#{r:02x}{g:02x}{b:02x}");
    rune::color::hex(&rgb).unwrap_or(Color::BLACK).alpha(a)
}

impl Deref for Theme {
    type Target = Kit;

    fn deref(&self) -> &Self::Target {
        &self.kit
    }
}

impl Theme {
    /// Builds the Astryx Neutral Dark palette (`@astryxdesign/theme-neutral` 0.7.17).
    pub fn neutral_dark() -> Self {
        let mut kit = Kit::neutral(true);
        // Core surfaces & text
        kit.c.page = rgba(0x1b1b1bff);
        kit.c.bg_base = rgba(0x1b1b1bff);
        kit.c.bg_deep = rgba(0x141414ff);
        kit.c.layer_01 = rgba(0x262626ff);
        kit.c.layer_02 = rgba(0x303030ff);
        kit.c.layer_03 = rgba(0x3a3a3aff);
        kit.c.layer_04 = rgba(0x525252ff);
        kit.c.bg_button_neutral = rgba(0x303030ff);
        kit.c.bg_inverse = rgba(0xf1f1f1ff);
        kit.c.bg_contrast = rgba(0xf1f1f1ff);
        kit.c.bg_accent = rgba(0xf1f1f1ff);
        kit.c.bg_icon_button_contrast = rgba(0xf1f1f1ff);
        kit.c.submit_fg = rgba(0x111111ff);
        kit.c.submit_icon = rgba(0x111111ff);
        kit.c.knob = rgba(0x262626ff);
        kit.c.knob_on = rgba(0x262626ff);
        kit.c.text_base = rgba(0xffffffff);
        kit.c.text_muted = rgba(0x9e9e9eff);
        kit.c.text_faint = rgba(0x737373ff);
        kit.c.text_inverse = rgba(0x111111ff);
        kit.c.text_contrast = rgba(0x111111ff);
        kit.c.text_accent = rgba(0xf1f1f1ff);
        kit.c.text_strong = rgba(0xffffffff);
        kit.c.text_weak = rgba(0x9e9e9eff);
        kit.c.text_invert_strong = rgba(0x111111ff);
        kit.c.std_text = rgba(0xffffffff);
        kit.c.icon_base = rgba(0xffffffff);
        kit.c.icon_muted = rgba(0x9e9e9eff);
        kit.c.icon_faint = rgba(0x737373ff);
        kit.c.icon_weaker = rgba(0x9e9e9eff);
        kit.c.icon_inverse = rgba(0x111111ff);
        kit.c.icon_contrast = rgba(0x111111ff);
        kit.c.icon_accent = rgba(0xf1f1f1ff);
        kit.c.std_icon = rgba(0x9e9e9eff);
        kit.c.std_icon_invert = rgba(0x111111ff);
        kit.c.std_icon_strong = rgba(0xffffffff);
        kit.c.border_muted = rgba(0xffffff1a);
        kit.c.border_base = rgba(0xffffff24);
        kit.c.border_strong = rgba(0x525252ff);
        kit.c.border_focus = rgba(0xf1f1f1ff);
        kit.c.border_weak = rgba(0xffffff1a);
        kit.c.border_hover = rgba(0xffffff33);
        kit.c.border_active = rgba(0xf1f1f1ff);
        kit.c.border_disabled = rgba(0xffffff14);
        kit.c.std_border = rgba(0xffffff24);
        kit.c.surface_base = rgba(0x262626ff);
        kit.c.surface_weak = rgba(0x262626ff);
        kit.c.surface_hover = rgba(0x303030ff);
        kit.c.surface_raised = rgba(0x262626ff);
        kit.c.surface_raised_base = rgba(0x262626ff);
        kit.c.surface_raised_hover = rgba(0x303030ff);
        kit.c.surface_float = rgba(0xf1f1f1ff);
        kit.c.surface_disabled = rgba(0x1f1f1fff);
        kit.c.hover = rgba(0xffffff0d);
        kit.c.pressed = rgba(0xffffff1a);
        kit.c.contrast_hover = rgba(0x0000001a);
        kit.c.contrast_pressed = rgba(0x0000002e);
        kit.c.scrim = rgba(0x000000cc);

        // Status roles
        kit.c.success = StateColors {
            bg: rgba(0x2b422bff),
            fg: rgba(0x90ca90ff),
            border: rgba(0x90ca9044),
            icon: rgba(0x90ca90ff),
        };
        kit.c.warning = StateColors {
            bg: rgba(0x453a1cff),
            fg: rgba(0xeec448ff),
            border: rgba(0xeec44844),
            icon: rgba(0xeec448ff),
        };
        kit.c.danger = StateColors {
            bg: rgba(0x5b2b28ff),
            fg: rgba(0xffaea7ff),
            border: rgba(0xffaea744),
            icon: rgba(0xffaea7ff),
        };
        kit.c.info = StateColors {
            bg: rgba(0x1d354dff),
            fg: rgba(0xa1caffff),
            border: rgba(0xa1caff44),
            icon: rgba(0xa1caffff),
        };

        // Crisp uniform corner radii matching card backgrounds (no oversized capsule pills)
        kit.radius.xs = 4.0;
        kit.radius.sm = 6.0;
        kit.radius.md = 8.0;
        kit.radius.lg = 8.0;
        kit.radius.xl = 8.0;

        // Flat Astryx neutral buttons & Lucide glyphs for all rune-kit controls
        kit.elevation.button_neutral = Vec::new();
        kit.glyph.chevron_down = &icons::CHEVRON_DOWN;
        kit.glyph.chevron_up = &icons::CHEVRON_UP;
        kit.glyph.check_small = &icons::CHECK;
        kit.glyph.close = &icons::CLOSE;

        // Astryx Neutral Dark Switch geometry & flat look (40x24 track, circular dark surface knob)
        let sw = SwitchMetrics {
            track_width: 40.0,
            track_height: 24.0,
            knob_width: 18.0,
            knob_height: 18.0,
            inset: 3.0,
        };
        kit.metrics.switch = Some(BySize {
            mini: sw,
            small: sw,
            regular: sw,
            large: sw,
            extra_large: sw,
        });
        kit.metrics.switch_look = Some(SwitchLook::flat(&kit));

        Self {
            kit,
            danger_solid: rgba(0xd92d20ff),
            danger_hover: rgba(0xb42318ff),
            danger_press: rgba(0x912018ff),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    Primary,
    Secondary,
    Ghost,
    Destructive,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Size {
    Regular,
    Large,
}

/// Astryx-styled wrapper around `rune_kit::Button`.
pub fn button<S: 'static>(
    theme: &Theme,
    key: impl Into<String>,
    label: impl Into<String>,
    glyph: Option<&'static Icon>,
    variant: Variant,
    size: Size,
    disabled: bool,
    on_press: Option<Box<dyn Fn(&mut S, &mut Tx) + 'static>>,
) -> El {
    let rk_variant = match variant {
        Variant::Primary => ButtonVariant::Contrast,
        Variant::Secondary => ButtonVariant::Neutral,
        Variant::Ghost => ButtonVariant::GhostMuted,
        Variant::Destructive => ButtonVariant::Danger,
    };
    let rk_size = match size {
        Size::Regular => ControlSize::Large,
        Size::Large => ControlSize::ExtraLarge,
    };
    let mut btn = Button::new(label)
        .variant(rk_variant)
        .control_size(rk_size)
        .state(if disabled { State::Disabled } else { State::Rest });
    if let Some(ic) = glyph {
        btn = btn.icon(ic);
    }
    if let Some(cb) = on_press {
        btn = btn.on_press_tx(move |app: &mut S, tx| cb(app, tx));
    }
    let built = btn.build(&theme.kit).key(key.into());
    if variant == Variant::Destructive && !disabled {
        built
            .fill(theme.danger_solid)
            .hover(theme.danger_hover)
            .press(theme.danger_press)
    } else {
        built
    }
}

/// Large hero Astryx button (primary white, secondary neutral, or destructive) with enlarged size and text.
pub fn hero_button<S: 'static>(
    theme: &Theme,
    key: impl Into<String>,
    label: impl Into<String>,
    glyph: &'static Icon,
    variant: Variant,
    disabled: bool,
    on_press: Option<Box<dyn Fn(&mut S, &mut Tx) + 'static>>,
) -> El {
    let label_str = label.into();
    let display_label = label_str.clone();
    let (rk_variant, ink_color) = match variant {
        Variant::Primary => (ButtonVariant::Contrast, theme.kit.c.text_contrast),
        Variant::Destructive => (ButtonVariant::Danger, theme.kit.c.text_base),
        _ => (ButtonVariant::Neutral, theme.kit.c.text_base),
    };
    let mut btn = Button::new(label_str)
        .variant(rk_variant)
        .control_size(ControlSize::ExtraLarge)
        .state(if disabled { State::Disabled } else { State::Rest })
        .label_with(move |_font, _ink| {
            row()
                .gap(10.0)
                .center_y()
                .child(icon(glyph, 20.0).color(ink_color))
                .child(
                    text(display_label)
                        .font(TextStyle::new(18.0, 600.0))
                        .color(ink_color),
                )
        });
    if let Some(cb) = on_press {
        btn = btn.on_press_tx(move |app: &mut S, tx| cb(app, tx));
    }
    let built = btn
        .build(&theme.kit)
        .key(key.into())
        .w(204.0)
        .h(54.0)
        .radius(theme.kit.radius.lg);
    if variant == Variant::Destructive && !disabled {
        built
            .fill(theme.danger_solid)
            .hover(theme.danger_hover)
            .press(theme.danger_press)
    } else if variant == Variant::Secondary {
        built.border(1.0, theme.kit.c.border_strong)
    } else {
        built
    }
}

/// Astryx-styled wrapper around `rune_kit::IconButton`.
pub fn icon_button<S: 'static>(
    theme: &Theme,
    key: impl Into<String>,
    label: impl Into<String>,
    glyph: &'static Icon,
    neutral: bool,
    danger_hover: bool,
    size: Size,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let rk_variant = if neutral {
        IconButtonVariant::Neutral
    } else {
        IconButtonVariant::GhostMuted
    };
    let rk_size = match size {
        Size::Regular => ControlSize::Regular,
        Size::Large => ControlSize::Large,
    };
    let built = IconButton::new(glyph)
        .label(label)
        .variant(rk_variant)
        .control_size(rk_size)
        .on_press_tx(on_press)
        .build(&theme.kit)
        .key(key.into());
    if danger_hover {
        built.hover(theme.danger_solid).press(theme.danger_hover)
    } else {
        built
    }
}

/// Astryx-styled wrapper around `rune_kit::Select`.
#[allow(clippy::too_many_arguments)]
pub fn select<S: 'static>(
    theme: &Theme,
    key: &str,
    title: &str,
    current: &str,
    labels: &[String],
    width: f32,
    min_menu_w: f32,
    placement: Placement,
    disabled: bool,
    open: bool,
    on_toggle: impl Fn(&mut S) + 'static,
    on_close: impl Fn(&mut S) + 'static,
    on_choose: impl Fn(&mut S, &str, &mut Tx) + Clone + 'static,
    overlays: &mut Vec<El>,
) -> El {
    let first_overlay = overlays.len();
    let trigger = Select::new(key, labels)
        .label(title)
        .current(Some(current))
        .width(width)
        .appearance(SelectAppearance::Field)
        .placement(placement)
        .disabled(disabled)
        .open(open)
        .on_toggle(on_toggle)
        .on_close(on_close)
        .on_choose(on_choose)
        .build(&theme.kit, overlays);
    if let Some(menu) = overlays[first_overlay..].last_mut() {
        menu.set_min_w(min_menu_w);
    }
    trigger.fill(theme.kit.c.bg_button_neutral)
}

/// Astryx-styled wrapper around `rune_kit::Switch`.
pub fn switch<S: 'static>(
    theme: &Theme,
    key: &str,
    label: &str,
    checked: bool,
    disabled: bool,
    on_toggle: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    Switch::new(checked)
        .label(label)
        .hide_label()
        .flat()
        .disabled(disabled)
        .on_toggle_tx(on_toggle)
        .build(&theme.kit)
        .key(key.to_owned())
}

/// Astryx-styled wrapper around `rune_kit::TextInput`.
pub fn text_input<S: 'static>(
    theme: &Theme,
    key: &str,
    value: &rune::TextEdit,
    label: &str,
    placeholder: &str,
    disabled: bool,
    on_edit: impl Fn(&mut S) -> &mut rune::TextEdit + 'static,
    on_change: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    TextInput::new(value)
        .width(None)
        .label(label)
        .placeholder(placeholder)
        .disabled(disabled)
        .on_edit(on_edit)
        .on_change(on_change)
        .build(&theme.kit)
        .key(key.to_owned())
        .fill(theme.kit.c.bg_deep)
        .hover(theme.kit.c.bg_base)
        .border(1.0, theme.kit.c.border_base)
}

/// Astryx-styled wrapper around `rune_kit::Loader`.
pub fn loader(theme: &Theme, key: &str, size: f32) -> El {
    Loader::new()
        .size(size)
        .color(theme.kit.c.text_base)
        .build(&theme.kit)
        .key(key.to_owned())
}

/// Astryx-styled horizontal divider wrapping `rune_kit::Divider`.
pub fn divider(theme: &Theme) -> El {
    Divider::horizontal()
        .build(&theme.kit)
        .fill(theme.kit.c.border_muted)
}

/// Astryx-styled vertical divider wrapping `rune_kit::Divider`.
pub fn v_divider(theme: &Theme) -> El {
    Divider::vertical()
        .build(&theme.kit)
        .fill(theme.kit.c.border_muted)
}

/// Astryx-styled status badge (`Success` pill).
pub fn active_badge(theme: &Theme, label: &str) -> El {
    let c = &theme.kit.c;
    row()
        .role("status")
        .label(label.to_owned())
        .center()
        .h(22.0)
        .px(8.0)
        .radius(theme.kit.radius.xs)
        .fill(c.success.bg)
        .border(1.0, c.success.border)
        .child(
            text(label)
                .font(TextStyle::new(12.0, 600.0))
                .color(c.success.fg)
                .a11y_hidden(),
        )
}

/// Astryx-styled wrapper around `rune_kit::ScrollBar` + scrollable viewport.
pub fn scroll_area(theme: &Theme, key: &str, content: El) -> El {
    col()
        .key(key.to_owned())
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .scroll_fade(
            ScrollFade::feather(18.0).stops(&[(0.25, 0.16), (0.5, 0.5), (0.75, 0.84)]),
        )
        .child(content)
        .scroll_bar(&theme.kit)
}

/// Astryx-styled toast card container (container radius 12, layer_01, border_muted).
pub fn toast_shell(theme: &Theme, id: u64, title: String, description: String) -> El {
    let c = &theme.kit.c;
    let r = theme.kit.radius.lg;
    col()
        .key(format!("toast-{id}"))
        .role("status")
        .label(title)
        .description(description)
        .max_w(360.0)
        .padding(12.0)
        .gap(10.0)
        .radius(r)
        .clip_rounded(r)
        .fill(c.layer_01)
        .border(1.0, c.border_muted)
}

/// Astryx-styled wrapper around `rune_kit::ToastRegion`.
pub fn toast_region(theme: &Theme, toast: El) -> El {
    ToastRegion::new().toast(toast).build(&theme.kit)
}

/// Astryx-styled wrapper around `rune_kit::root`.
pub fn root(shell: El, overlays: Vec<El>) -> El {
    rune_kit::root(shell, overlays)
}
