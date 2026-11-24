use std::sync::Arc;

use astryx_gpui::{
    Badge, Button, ButtonStyle, Divider, Dropdown, Icon, LucideIcon, OverlayHost, Spinner,
    SpinnerSize, Switch, TextInput, Theme, Tone, Tooltip, scroll_area,
};
use gpui::{prelude::*, *};

use crate::profile::{
    ANISOTROPIES, COMPAT_MODES, FOV_SCALES, MODES, Preset, RATES, SHADOW_SIZES, SIZES, Slot,
};
use crate::trophy_data::{Tier, tier_color};
use crate::{DEFAULT_PAD, Launcher, Page, Picker, SettingsTab};

const ICON: &[u8] = include_bytes!("../../../../pistonport/launcher/pistonport.png");
const DUALSHOCK_STICK: &[u8] =
    include_bytes!("../../../assets/pads/icons/playstation/playstation_stick_l.png");
const XBOX_STICK: &[u8] = include_bytes!("../../../assets/pads/icons/xbox/xbox_stick_l.png");

macro_rules! pad_art {
    ($system:literal, $name:literal) => {
        include_bytes!(concat!(
            "../../../assets/pads/icons/",
            $system,
            "/",
            $name,
            ".png"
        ))
    };
}

const DUALSHOCK_ART: [&[u8]; 15] = [
    pad_art!("playstation", "playstation_trigger_r2"),
    pad_art!("playstation", "playstation_trigger_l2"),
    pad_art!("playstation", "playstation_button_color_square"),
    pad_art!("playstation", "playstation_button_color_cross"),
    pad_art!("playstation", "playstation_button_color_circle"),
    pad_art!("playstation", "playstation4_button_options"),
    pad_art!("playstation", "playstation_button_color_triangle"),
    pad_art!("playstation", "playstation_trigger_l1"),
    pad_art!("playstation", "playstation_trigger_r1"),
    pad_art!("playstation", "playstation_button_l3"),
    pad_art!("playstation", "playstation_button_r3"),
    pad_art!("playstation", "playstation_dpad_up"),
    pad_art!("playstation", "playstation_dpad_down"),
    pad_art!("playstation", "playstation_dpad_left"),
    pad_art!("playstation", "playstation_dpad_right"),
];

const XBOX_ART: [&[u8]; 15] = [
    pad_art!("xbox", "xbox_rt"),
    pad_art!("xbox", "xbox_lt"),
    pad_art!("xbox", "xbox_button_color_x"),
    pad_art!("xbox", "xbox_button_color_a"),
    pad_art!("xbox", "xbox_button_color_b"),
    pad_art!("xbox", "xbox_button_menu"),
    pad_art!("xbox", "xbox_button_color_y"),
    pad_art!("xbox", "xbox_lb"),
    pad_art!("xbox", "xbox_rb"),
    pad_art!("xbox", "xbox_ls"),
    pad_art!("xbox", "xbox_rs"),
    pad_art!("xbox", "xbox_dpad_up"),
    pad_art!("xbox", "xbox_dpad_down"),
    pad_art!("xbox", "xbox_dpad_left"),
    pad_art!("xbox", "xbox_dpad_right"),
];

const XBOX_LABELS: [&str; 15] = [
    "RT",
    "LT",
    "X",
    "A",
    "B",
    "Menu",
    "Y",
    "LB",
    "RB",
    "LS Click",
    "RS Click",
    "D-Pad Up",
    "D-Pad Down",
    "D-Pad Left",
    "D-Pad Right",
];

fn png_image(bytes: &'static [u8]) -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Png, bytes.to_vec()))
}

pub(crate) struct Artwork {
    pub(crate) cover: Option<Arc<Image>>,
    icon: Arc<Image>,
    dualshock_stick: Arc<Image>,
    xbox_stick: Arc<Image>,
    dualshock: [Arc<Image>; 15],
    xbox: [Arc<Image>; 15],
}

impl Artwork {
    pub(crate) fn load() -> Self {
        Self {
            cover: None,
            icon: png_image(ICON),
            dualshock_stick: png_image(DUALSHOCK_STICK),
            xbox_stick: png_image(XBOX_STICK),
            dualshock: DUALSHOCK_ART.map(png_image),
            xbox: XBOX_ART.map(png_image),
        }
    }
}

fn parse_hex_color(hex: &str, fallback: Hsla) -> Hsla {
    let raw = hex.trim_start_matches('#');
    u32::from_str_radix(raw, 16)
        .ok()
        .map(|val| rgb(val).into())
        .unwrap_or(fallback)
}

fn body_text(t: Theme, value: impl Into<SharedString>) -> Div {
    div()
        .font_family(t.body_font())
        .text_size(t.body_size())
        .line_height(t.body_line())
        .text_color(t.text)
        .child(value.into())
}

fn muted_text(t: Theme, value: impl Into<SharedString>) -> Div {
    div()
        .font_family(t.body_font())
        .text_size(t.body_size())
        .line_height(t.body_line())
        .text_color(t.muted)
        .child(value.into())
}

fn medium_text(t: Theme, value: impl Into<SharedString>) -> Div {
    div()
        .font_family(t.body_font())
        .text_size(t.body_size())
        .line_height(t.body_line())
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(t.text)
        .child(value.into())
}

fn heading_text(t: Theme, value: impl Into<SharedString>) -> Div {
    div()
        .font_family(t.heading_font())
        .text_size(px(20.))
        .line_height(px(26.))
        .font_weight(FontWeight::BOLD)
        .text_color(t.text)
        .child(value.into())
}

fn art_box(image: Option<&Arc<Image>>, width: f32, height: f32) -> Div {
    let container = div()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .flex()
        .items_center()
        .justify_center();
    if let Some(image) = image {
        container.child(
            img(image.clone())
                .w(px(width))
                .h(px(height))
                .object_fit(ObjectFit::Contain),
        )
    } else {
        container
    }
}

pub(crate) fn render(
    app: &mut Launcher,
    _window: &mut Window,
    cx: &mut Context<Launcher>,
) -> impl IntoElement {
    let t = Theme::get(cx);
    let view = cx.entity();

    let brand = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .window_control_area(WindowControlArea::Drag)
        .child(art_box(Some(&app.assets.icon), 30., 30.))
        .child(
            div()
                .font_family(t.heading_font())
                .text_size(px(18.))
                .font_weight(FontWeight::BOLD)
                .text_color(t.text)
                .child("PistonPort"),
        )
        .child(muted_text(t, concat!("v", env!("CARGO_PKG_VERSION"))));

    let mut header = div()
        .id("header")
        .flex_none()
        .h(px(52.))
        .px(px(18.))
        .gap(px(8.))
        .bg(t.sidebar)
        .border_b_1()
        .border_color(t.border)
        .flex()
        .items_center()
        .child(brand);

    if let Some(Ok(update)) = &app.update_info
        && update.available
    {
        let url = update.url.clone();
        let asset_url = update.asset_url.clone();
        let pill_label = if app.installing_update {
            "Updating…".to_owned()
        } else {
            format!("Update {}", update.tag)
        };
        let v = view.clone();
        header = header.child(
            Button::new("header-update-pill", pill_label)
                .icon(LucideIcon::Upload)
                .style(ButtonStyle::Primary)
                .disabled(app.installing_update)
                .on_click(move |_, _, cx| {
                    let asset_url = asset_url.clone();
                    let url = url.clone();
                    v.update(cx, |app, cx| {
                        if app.page == Page::Settings && app.settings_tab == SettingsTab::System {
                            app.install_update(asset_url, url, cx);
                        } else {
                            app.page = Page::Settings;
                            app.settings_tab = SettingsTab::System;
                            cx.notify();
                        }
                    });
                }),
        );
    }

    header = header.child(
        div()
            .flex_1()
            .h_full()
            .window_control_area(WindowControlArea::Drag),
    );

    if app.page != Page::Welcome {
        let tabs = [
            ("Garage", "nav-garage", LucideIcon::Flag, Page::Garage),
            (
                "Settings",
                "nav-settings",
                LucideIcon::SlidersHorizontal,
                Page::Settings,
            ),
            (
                "Controls",
                "nav-controls",
                LucideIcon::Gamepad2,
                Page::Controls,
            ),
            ("Saves", "nav-saves", LucideIcon::Save, Page::Saves),
            ("Trophies", "nav-trophies", LucideIcon::Trophy, Page::Trophies),
        ];
        let nav = div()
            .id("navigation")
            .flex()
            .items_center()
            .gap(px(4.))
            .children(tabs.into_iter().map(|(label, id, icon, page)| {
                let style = if app.page == page {
                    ButtonStyle::Secondary
                } else {
                    ButtonStyle::Ghost
                };
                let v = view.clone();
                Button::new(id, label)
                    .icon(icon)
                    .style(style)
                    .on_click(move |_, _, cx| {
                        v.update(cx, |app, cx| app.set_page(page, cx));
                    })
            }));
        header = header.child(nav).child(
            div()
                .flex_1()
                .h_full()
                .window_control_area(WindowControlArea::Drag),
        );
    }

    let v_coffee = view.clone();
    header = header
        .child(
            Button::icon_only("buy-coffee", "Buy Me a Coffee", LucideIcon::Coffee)
                .style(ButtonStyle::Ghost)
                .tooltip(Tooltip::new("Buy Me a Coffee"))
                .on_click(move |_, _, cx| {
                    v_coffee.update(cx, |app, cx| app.open_coffee(cx));
                }),
        )
        .child(
            Button::icon_only("minimize", "Minimize", LucideIcon::Minus)
                .style(ButtonStyle::Secondary)
                .on_click(|_, window, _| window.minimize_window()),
        )
        .child(
            Button::icon_only("close", "Close", LucideIcon::X)
                .style(ButtonStyle::Destructive)
                .on_click(|_, window, _| window.remove_window()),
        );

    let page_body: AnyElement = match app.page {
        Page::Welcome => welcome(app, t, &view).into_any_element(),
        Page::Garage => garage(app, t, &view).into_any_element(),
        Page::Saves => saves(app, t, &view).into_any_element(),
        Page::Settings => settings(app, t, &view, cx).into_any_element(),
        Page::Controls => controls(app, t, &view).into_any_element(),
        Page::Trophies => trophies(app, t).into_any_element(),
    };

    let mut shell = div()
        .id("shell")
        .size_full()
        .flex()
        .flex_col()
        .bg(t.background)
        .font_family(t.body_font())
        .text_color(t.text)
        .track_focus(&app.focus)
        .child(header)
        .child(page_body);

    if app.page != Page::Welcome {
        shell = shell.child(footer(app, t, &view));
    }

    OverlayHost::mount(&app.overlays, shell)
}

fn source_actions(app: &Launcher, view: &Entity<Launcher>) -> Div {
    let v_pkg = view.clone();
    let v_dir = view.clone();
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            Button::new("pick-pkg", "Choose PKG…")
                .icon(LucideIcon::Package)
                .style(ButtonStyle::Primary)
                .disabled(app.busy)
                .on_click(move |_, _, cx| {
                    v_pkg.update(cx, |app, cx| app.choose(Picker::Package, cx));
                }),
        )
        .child(
            Button::new("pick-folder", "Choose Folder…")
                .icon(LucideIcon::FolderOpen)
                .style(ButtonStyle::Secondary)
                .disabled(app.busy)
                .on_click(move |_, _, cx| {
                    v_dir.update(cx, |app, cx| app.choose(Picker::Folder, cx));
                }),
        )
}

fn welcome(app: &Launcher, t: Theme, view: &Entity<Launcher>) -> Stateful<Div> {
    let page = div()
        .id("welcome-page")
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(14.))
        .p(px(28.));
    if app.busy {
        let label = if app.status.is_empty() {
            "Loading Cars 3: Driven to Win…"
        } else {
            &app.status
        };
        return page
            .child(Spinner::new("welcome-loader").size(SpinnerSize::ExtraLarge))
            .child(muted_text(t, label.to_owned()));
    }
    page.child(heading_text(t, "Choose Your Game Source"))
        .child(muted_text(
            t,
            "Select a playable PS4 PKG or the folder containing eboot.bin.",
        ))
        .child(source_actions(app, view))
}

fn garage(app: &Launcher, t: Theme, view: &Entity<Launcher>) -> Stateful<Div> {
    let mut page = div()
        .id("garage-page")
        .relative()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .bg(t.background);

    if let Some(cover) = app.assets.cover.as_ref() {
        let stage = div()
            .id(("garage-bg", app.backdrop_seq as usize))
            .absolute()
            .inset_0()
            .overflow_hidden()
            .flex()
            .flex_col()
            .justify_end()
            .child(
                img(cover.clone())
                    .w_full()
                    .min_h_full()
                    .object_fit(ObjectFit::Cover),
            );
        page = page.child(stage);
    }

    let play_btn = if app.playing {
        let label = if app.stopping { "Stopping…" } else { "Stop" };
        let v = view.clone();
        Button::new("stop", label)
            .icon(LucideIcon::Square)
            .style(ButtonStyle::Destructive)
            .disabled(app.stopping)
            .on_click(move |_, _, cx| {
                v.update(cx, |app, cx| app.stop_game(cx));
            })
    } else {
        let v = view.clone();
        Button::new("play", "Play")
            .icon(LucideIcon::Play)
            .style(ButtonStyle::Primary)
            .disabled(app.busy)
            .on_click(move |_, _, cx| {
                v.update(cx, |app, cx| app.commit(true, cx));
            })
    };

    let overlay = div()
        .id("garage-play-overlay")
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .justify_center()
        .items_end()
        .pr(px(44.))
        .child(div().w(px(176.)).child(play_btn));

    page.child(overlay)
}

fn footer(app: &Launcher, t: Theme, view: &Entity<Launcher>) -> Stateful<Div> {
    let status_color = if app.error { t.danger } else { t.text };
    let res_label = SIZES
        .iter()
        .find(|c| c.0 == app.settings.size)
        .map_or(app.settings.size.as_str(), |c| c.1);
    let summary = format!(
        "{}  ·  {}  ·  {}  ·  Vulkan",
        res_label, app.settings.rate, app.settings.mode
    );
    let status = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(3.))
        .child(body_text(t, app.status.clone()).text_color(status_color))
        .child(muted_text(t, summary));

    let mut frame = div()
        .id("footer")
        .flex_none()
        .h(px(74.))
        .pb(px(8.))
        .px(px(22.))
        .bg(t.sidebar)
        .border_t_1()
        .border_color(t.border)
        .flex()
        .items_center()
        .gap(px(14.))
        .child(status);

    if app.page != Page::Trophies {
        return frame;
    }

    let options: Vec<String> = app.slots.iter().map(|s| s.label.clone()).collect();
    let selected = app.slots.iter().position(|s| s.id == app.selected.id);
    let slots = app.slots.clone();
    let v = view.clone();
    let slot_dropdown = div().w(px(240.)).child(
        Dropdown::new("save-slot", options, selected, move |idx, _, cx| {
            if let Some(slot) = slots.get(idx).cloned() {
                v.update(cx, |app, cx| app.select_slot(slot, cx));
            }
        })
        .disabled(app.busy),
    );

    frame = frame.child(
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(muted_text(t, "Save Slot"))
            .child(slot_dropdown),
    );
    frame
}

fn page_frame(
    t: Theme,
    id: &'static str,
    title: &'static str,
    actions: impl IntoElement,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex_1()
        .min_h_0()
        .bg(t.background)
        .flex()
        .flex_col()
        .gap(px(14.))
        .px(px(26.))
        .py(px(15.))
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .child(heading_text(t, title))
                .child(actions),
        )
}

fn section_heading(t: Theme, label: &str) -> Div {
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(6.))
        .pb(px(4.))
        .child(
            div()
                .font_family(t.body_font())
                .text_size(px(11.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.muted)
                .child(label.to_uppercase()),
        )
        .child(Divider::horizontal())
}

fn setting_row(t: Theme, label: &str, control: impl IntoElement) -> Div {
    div()
        .w_full()
        .h(px(36.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .child(body_text(t, label.to_owned()))
        .child(control)
}

fn dropdown_box(
    id: impl Into<ElementId>,
    width: f32,
    options: Vec<String>,
    selected: Option<usize>,
    disabled: bool,
    on_change: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    div().w(px(width)).child(
        Dropdown::new(id, options, selected, on_change)
            .disabled(disabled)
            .placeholder("Custom"),
    )
}

fn switch_box(
    id: impl Into<ElementId>,
    checked: bool,
    disabled: bool,
    on_change: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> Div {
    div()
        .when(disabled, |d| d.opacity(0.5))
        .child(Switch::new(id, "", checked, move |val, w, cx| {
            if !disabled {
                on_change(val, w, cx);
            }
        }))
}

fn settings(
    app: &Launcher,
    t: Theme,
    view: &Entity<Launcher>,
    cx: &App,
) -> Stateful<Div> {
    let cfg = &app.settings;
    let disabled = app.busy;

    let has_update = matches!(&app.update_info, Some(Ok(info)) if info.available);
    let system_label = if has_update {
        "Source & Updates (1)"
    } else {
        "Source & Updates"
    };
    let group_tabs = [
        ("Display & Graphics", "tab-graphics", SettingsTab::Graphics),
        (
            "Upscaling & Hardware",
            "tab-upscaling",
            SettingsTab::Upscaling,
        ),
        ("Gameplay & Audio", "tab-gameplay", SettingsTab::Gameplay),
        (system_label, "tab-system", SettingsTab::System),
    ];
    let tab_bar = div()
        .id("settings-group-tabs")
        .w_full()
        .p(px(4.))
        .gap(px(6.))
        .bg(t.surface)
        .rounded(t.container_radius())
        .flex()
        .items_center()
        .children(group_tabs.into_iter().map(|(label, id, tab)| {
            let style = if app.settings_tab == tab {
                ButtonStyle::Primary
            } else {
                ButtonStyle::Ghost
            };
            let v = view.clone();
            Button::new(id, label)
                .style(style)
                .on_click(move |_, _, cx| {
                    v.update(cx, |app, cx| app.set_settings_tab(tab, cx));
                })
        }));

    let content: Div = match app.settings_tab {
        SettingsTab::Graphics => {
            let v_mode = view.clone();
            let mode = dropdown_box(
                "display-mode",
                172.,
                MODES.iter().map(|c| c.1.to_owned()).collect(),
                MODES.iter().position(|c| *c == cfg.mode),
                disabled,
                move |idx, _, cx| {
                    if let Some(&choice) = MODES.get(idx) {
                        v_mode.update(cx, |app, cx| {
                            app.mutate_settings(|s| s.mode = choice, cx)
                        });
                    }
                },
            );

            let v_rate = view.clone();
            let rate = dropdown_box(
                "frame-limit",
                172.,
                RATES.iter().map(|c| c.1.to_owned()).collect(),
                RATES.iter().position(|c| *c == cfg.rate),
                disabled,
                move |idx, _, cx| {
                    if let Some(&choice) = RATES.get(idx) {
                        v_rate.update(cx, |app, cx| {
                            app.mutate_settings(|s| s.rate = choice, cx)
                        });
                    }
                },
            );

            let v_size = view.clone();
            let size_dd = dropdown_box(
                "render-resolution",
                172.,
                SIZES.iter().map(|c| c.1.to_owned()).collect(),
                SIZES.iter().position(|c| c.0 == cfg.size),
                disabled,
                move |idx, _, cx| {
                    if let Some(choice) = SIZES.get(idx) {
                        let val = choice.0.to_owned();
                        v_size.update(cx, |app, cx| {
                            app.mutate_settings(|s| s.size = val, cx)
                        });
                    }
                },
            );

            let v_shadow = view.clone();
            let shadow = dropdown_box(
                "shadow-resolution",
                172.,
                SHADOW_SIZES.iter().map(|c| c.1.to_owned()).collect(),
                SHADOW_SIZES.iter().position(|c| *c == cfg.shadow),
                disabled,
                move |idx, _, cx| {
                    if let Some(&choice) = SHADOW_SIZES.get(idx) {
                        v_shadow.update(cx, |app, cx| {
                            app.mutate_settings(|s| s.shadow = choice, cx)
                        });
                    }
                },
            );

            let v_aniso = view.clone();
            let anisotropy = dropdown_box(
                "anisotropy",
                172.,
                ANISOTROPIES.iter().map(|c| c.1.to_owned()).collect(),
                ANISOTROPIES.iter().position(|c| *c == cfg.anisotropy),
                disabled,
                move |idx, _, cx| {
                    if let Some(&choice) = ANISOTROPIES.get(idx) {
                        v_aniso.update(cx, |app, cx| {
                            app.mutate_settings(|s| s.anisotropy = choice, cx)
                        });
                    }
                },
            );

            let preset_choices = [
                (Preset::Handheld, "Handheld (720p)"),
                (Preset::Balanced, "Balanced (1080p)"),
                (Preset::HighRefresh, "High Refresh (1440p)"),
                (Preset::Ultra, "Ultra (4K)"),
            ];
            let preset_idx = preset_choices.iter().position(|(preset, _)| {
                let mut expected = cfg.clone();
                expected.apply_preset(*preset);
                expected == *cfg
            });
            let v_preset = view.clone();
            let preset_select = dropdown_box(
                "quick-preset",
                215.,
                preset_choices.iter().map(|(_, l)| (*l).to_owned()).collect(),
                preset_idx,
                disabled,
                move |idx, _, cx| {
                    if let Some((preset, _)) = preset_choices.get(idx) {
                        let p = *preset;
                        v_preset.update(cx, |app, cx| app.apply_preset(p, cx));
                    }
                },
            );

            let presets = div()
                .w_full()
                .py(px(2.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.))
                .child(medium_text(t, "Quick Presets"))
                .child(preset_select);

            let v_vsync = view.clone();
            let left = div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(section_heading(t, "Display"))
                .child(setting_row(t, "Display Mode", mode))
                .child(setting_row(t, "Render Resolution", size_dd))
                .child(setting_row(t, "Frame Rate Limit", rate))
                .child(setting_row(
                    t,
                    "Vertical Sync (VSync)",
                    switch_box("vsync", cfg.vsync, disabled, move |val, _, cx| {
                        v_vsync.update(cx, |app, cx| app.mutate_settings(|s| s.vsync = val, cx));
                    }),
                ));

            let v_lod = view.clone();
            let v_mb = view.clone();
            let v_bloom = view.clone();
            let right = div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(section_heading(t, "Rendering Quality"))
                .child(setting_row(t, "Shadow Resolution", shadow))
                .child(setting_row(t, "Anisotropic Filtering", anisotropy))
                .child(setting_row(
                    t,
                    "Force High LOD",
                    switch_box("high-lod", cfg.high_lod, disabled, move |val, _, cx| {
                        v_lod.update(cx, |app, cx| app.mutate_settings(|s| s.high_lod = val, cx));
                    }),
                ))
                .child(setting_row(
                    t,
                    "Motion Blur",
                    switch_box("motion-blur", cfg.motion_blur, disabled, move |val, _, cx| {
                        v_mb.update(cx, |app, cx| {
                            app.mutate_settings(|s| s.motion_blur = val, cx)
                        });
                    }),
                ))
                .child(setting_row(
                    t,
                    "Bloom",
                    switch_box("bloom", cfg.bloom, disabled, move |val, _, cx| {
                        v_bloom.update(cx, |app, cx| app.mutate_settings(|s| s.bloom = val, cx));
                    }),
                ));

            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(presets)
                .child(
                    div()
                        .w_full()
                        .flex()
                        .gap(px(32.))
                        .child(left)
                        .child(right),
                )
        }
        SettingsTab::Upscaling => {
            let v_compat = view.clone();
            let compat = dropdown_box(
                "compat-mode",
                172.,
                COMPAT_MODES.iter().map(|c| c.1.to_owned()).collect(),
                COMPAT_MODES.iter().position(|c| *c == cfg.compat),
                disabled,
                move |idx, _, cx| {
                    if let Some(&choice) = COMPAT_MODES.get(idx) {
                        v_compat.update(cx, |app, cx| {
                            app.mutate_settings(|s| s.compat = choice, cx)
                        });
                    }
                },
            );

            let mut gpu_options = vec![("auto".to_owned(), "Auto".to_owned())];
            for (id, name) in &app.hardware.gpus {
                gpu_options.push((id.clone(), format!("#{id}: {name}")));
            }
            let gpu_idx = gpu_options.iter().position(|(id, _)| id == &cfg.gpu_id);
            let gpu_ids: Vec<String> = gpu_options.iter().map(|(id, _)| id.clone()).collect();
            let v_gpu = view.clone();
            let gpu = dropdown_box(
                "gpu-adapter",
                215.,
                gpu_options.into_iter().map(|(_, l)| l).collect(),
                gpu_idx,
                disabled,
                move |idx, _, cx| {
                    if let Some(id) = gpu_ids.get(idx).cloned() {
                        v_gpu.update(cx, |app, cx| {
                            app.mutate_settings(|s| s.gpu_id = id, cx)
                        });
                    }
                },
            );

            let mut monitor_options = vec![(String::new(), "Primary Display".to_owned())];
            for (id, label) in &app.hardware.monitors {
                monitor_options.push((id.clone(), label.clone()));
            }
            let monitor_idx = monitor_options
                .iter()
                .position(|(id, _)| id == &cfg.monitor);
            let monitor_ids: Vec<String> =
                monitor_options.iter().map(|(id, _)| id.clone()).collect();
            let v_mon = view.clone();
            let monitor = dropdown_box(
                "display-monitor",
                215.,
                monitor_options.into_iter().map(|(_, l)| l).collect(),
                monitor_idx,
                disabled,
                move |idx, _, cx| {
                    if let Some(id) = monitor_ids.get(idx).cloned() {
                        v_mon.update(cx, |app, cx| {
                            app.mutate_settings(|s| s.monitor = id, cx)
                        });
                    }
                },
            );

            let rcas_vals: Vec<u16> = (0..=100).step_by(5).collect();
            let rcas_idx = rcas_vals.iter().position(|&v| v == cfg.rcas_strength);
            let v_rcas_str = view.clone();
            let rcas_strength = dropdown_box(
                "rcas-strength",
                100.,
                rcas_vals.iter().map(|v| format!("{v}%")).collect(),
                rcas_idx,
                disabled,
                move |idx, _, cx| {
                    if let Some(&val) = rcas_vals.get(idx) {
                        v_rcas_str.update(cx, |app, cx| {
                            app.mutate_settings(|s| s.rcas_strength = val, cx)
                        });
                    }
                },
            );

            let v_fsr = view.clone();
            let v_rcas = view.clone();
            let v_async = view.clone();
            let left = div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(section_heading(t, "Upscaling & Shaders"))
                .child(setting_row(
                    t,
                    "FSR 1 Upscaling",
                    switch_box("fsr1", cfg.fsr1, disabled, move |val, _, cx| {
                        v_fsr.update(cx, |app, cx| app.mutate_settings(|s| s.fsr1 = val, cx));
                    }),
                ))
                .child(setting_row(
                    t,
                    "RCAS Sharpening",
                    switch_box("rcas", cfg.rcas, disabled, move |val, _, cx| {
                        v_rcas.update(cx, |app, cx| app.mutate_settings(|s| s.rcas = val, cx));
                    }),
                ))
                .child(setting_row(t, "RCAS Strength", rcas_strength))
                .child(setting_row(
                    t,
                    "Async Shaders",
                    switch_box("async-shaders", cfg.async_shaders, disabled, move |val, _, cx| {
                        v_async.update(cx, |app, cx| {
                            app.mutate_settings(|s| s.async_shaders = val, cx)
                        });
                    }),
                ));

            let right = div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(section_heading(t, "Hardware & Compatibility"))
                .child(setting_row(t, "GPU Adapter", gpu))
                .child(setting_row(t, "Monitor", monitor))
                .child(setting_row(t, "GPU Compatibility", compat));

            div().w_full().flex().gap(px(32.)).child(left).child(right)
        }
        SettingsTab::Gameplay => {
            let v_fov = view.clone();
            let fov = dropdown_box(
                "fov-scale",
                172.,
                FOV_SCALES.iter().map(|c| c.1.to_owned()).collect(),
                FOV_SCALES.iter().position(|c| *c == cfg.fov),
                disabled,
                move |idx, _, cx| {
                    if let Some(&choice) = FOV_SCALES.get(idx) {
                        v_fov.update(cx, |app, cx| {
                            app.mutate_settings(|s| s.fov = choice, cx)
                        });
                    }
                },
            );

            let vib_vals: Vec<u16> = (0..=100).step_by(10).collect();
            let vib_idx = vib_vals.iter().position(|&v| v == cfg.vibration);
            let v_vib = view.clone();
            let vibration = dropdown_box(
                "vibration",
                100.,
                vib_vals.iter().map(|v| format!("{v}%")).collect(),
                vib_idx,
                disabled,
                move |idx, _, cx| {
                    if let Some(&val) = vib_vals.get(idx) {
                        v_vib.update(cx, |app, cx| {
                            app.mutate_settings(|s| s.vibration = val, cx)
                        });
                    }
                },
            );

            let vol_vals: Vec<u16> = (0..=200).step_by(5).collect();
            let vol_idx = vol_vals.iter().position(|&v| v == cfg.volume);
            let v_vol = view.clone();
            let volume = dropdown_box(
                "volume",
                100.,
                vol_vals.iter().map(|v| format!("{v}%")).collect(),
                vol_idx,
                disabled,
                move |idx, _, cx| {
                    if let Some(&val) = vol_vals.get(idx) {
                        v_vol.update(cx, |app, cx| {
                            app.mutate_settings(|s| s.volume = val, cx)
                        });
                    }
                },
            );

            let v_skip = view.clone();
            let v_fps = view.clone();
            let v_kbd = view.clone();
            let left = div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(section_heading(t, "Camera & HUD"))
                .child(setting_row(t, "Camera FOV", fov))
                .child(setting_row(
                    t,
                    "Skip Intro Logos",
                    switch_box("skip-intro", cfg.skip_intro, disabled, move |val, _, cx| {
                        v_skip.update(cx, |app, cx| {
                            app.mutate_settings(|s| s.skip_intro = val, cx)
                        });
                    }),
                ))
                .child(setting_row(
                    t,
                    "Show Frame Rate",
                    switch_box("show-fps", cfg.fps, disabled, move |val, _, cx| {
                        v_fps.update(cx, |app, cx| app.mutate_settings(|s| s.fps = val, cx));
                    }),
                ))
                .child(setting_row(
                    t,
                    "Show Keyboard Hints",
                    switch_box(
                        "show-keyboard-hints",
                        cfg.keyboard_hints,
                        disabled,
                        move |val, _, cx| {
                            v_kbd.update(cx, |app, cx| {
                                app.mutate_settings(|s| s.keyboard_hints = val, cx)
                            });
                        },
                    ),
                ));

            let right = div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(section_heading(t, "Controller & Audio"))
                .child(setting_row(t, "Controller Vibration", vibration))
                .child(setting_row(t, "Master Volume", volume));

            div().w_full().flex().gap(px(32.)).child(left).child(right)
        }
        SettingsTab::System => {
            let current_source = app.source_text(cx);
            let identity = app
                .game_identity
                .as_ref()
                .filter(|(path, _)| path == current_source.trim())
                .map(|(_, id)| muted_text(t, id.clone()));

            let source_card = div()
                .w_full()
                .px(px(14.))
                .py(px(10.))
                .gap(px(7.))
                .bg(t.surface)
                .rounded(t.container_radius())
                .flex()
                .flex_col()
                .child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(medium_text(t, "Game Source"))
                        .children(identity),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div().flex_1().min_w_0().child(
                                TextInput::new(&app.source_field)
                                    .placeholder("Choose a playable PKG or extracted game folder")
                                    .disabled(disabled),
                            ),
                        )
                        .child(source_actions(app, view)),
                );

            let (update_title, update_detail, download_target) = if app.installing_update {
                (
                    "Downloading & Installing Update…".to_owned(),
                    "PistonPort will close, extract the new version, and restart automatically."
                        .to_owned(),
                    None,
                )
            } else if app.checking_update {
                (
                    "Checking GitHub Releases…".to_owned(),
                    format!("Installed version: v{}", env!("CARGO_PKG_VERSION")),
                    None,
                )
            } else {
                match &app.update_info {
                    Some(Ok(info)) if info.available => (
                        format!("New Release Available: {}", info.tag),
                        format!(
                            "{}  ·  Installed: v{}",
                            info.title,
                            env!("CARGO_PKG_VERSION")
                        ),
                        Some((info.asset_url.clone(), info.url.clone())),
                    ),
                    Some(Ok(info)) => (
                        format!("PistonPort is Up to Date (v{})", env!("CARGO_PKG_VERSION")),
                        format!("Latest GitHub Release: {} ({})", info.tag, info.title),
                        None,
                    ),
                    Some(Err(err)) => ("Update Check Unavailable".to_owned(), err.clone(), None),
                    None => (
                        format!("Installed Version: v{}", env!("CARGO_PKG_VERSION")),
                        "Check GitHub Releases for new PistonPort updates.".to_owned(),
                        None,
                    ),
                }
            };

            let mut update_actions = div().flex().items_center().gap(px(8.));
            if let Some((asset_url, fallback_url)) = download_target {
                let v = view.clone();
                update_actions = update_actions.child(
                    Button::new("download-update", "Update Now")
                        .icon(LucideIcon::Upload)
                        .style(ButtonStyle::Primary)
                        .disabled(app.busy || app.installing_update)
                        .on_click(move |_, _, cx| {
                            let asset_url = asset_url.clone();
                            let fallback_url = fallback_url.clone();
                            v.update(cx, |app, cx| app.install_update(asset_url, fallback_url, cx));
                        }),
                );
            }
            let v_check = view.clone();
            update_actions = update_actions.child(
                Button::new(
                    "check-update",
                    if app.checking_update {
                        "Checking…"
                    } else {
                        "Check for Updates"
                    },
                )
                .icon(LucideIcon::RotateCcw)
                .style(ButtonStyle::Secondary)
                .disabled(app.checking_update || app.installing_update)
                .on_click(move |_, _, cx| {
                    v_check.update(cx, |app, cx| app.check_update(cx));
                }),
            );

            let update_card = div()
                .w_full()
                .px(px(14.))
                .py(px(10.))
                .gap(px(14.))
                .bg(t.surface)
                .rounded(t.container_radius())
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(medium_text(t, update_title))
                        .child(muted_text(t, update_detail)),
                )
                .child(update_actions);

            let v_log = view.clone();
            let v_report = view.clone();
            let diag_card = div()
                .w_full()
                .px(px(14.))
                .py(px(10.))
                .gap(px(14.))
                .bg(t.surface)
                .rounded(t.container_radius())
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(medium_text(t, "Diagnostics & Crash Reports"))
                        .child(muted_text(
                            t,
                            "Open native-last.log or copy system specs, settings, and crash details to clipboard.",
                        )),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            Button::new("open-log", "Open Log")
                                .icon(LucideIcon::FolderOpen)
                                .style(ButtonStyle::Secondary)
                                .on_click(move |_, _, cx| {
                                    v_log.update(cx, |app, cx| app.open_log(cx));
                                }),
                        )
                        .child(
                            Button::new("copy-report", "Copy Crash Report")
                                .icon(LucideIcon::Package)
                                .style(ButtonStyle::Secondary)
                                .disabled(disabled)
                                .on_click(move |_, _, cx| {
                                    v_report.update(cx, |app, cx| app.copy_crash_report(cx));
                                }),
                        ),
                );

            let v_coffee = view.clone();
            let support_card = div()
                .w_full()
                .px(px(14.))
                .py(px(10.))
                .gap(px(14.))
                .bg(t.surface)
                .rounded(t.container_radius())
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(medium_text(t, "Support PistonPort"))
                        .child(muted_text(
                            t,
                            "Enjoying Cars 3: Driven to Win on PC? Support ongoing development and updates.",
                        )),
                )
                .child(
                    Button::new("support-coffee", "Buy Me a Coffee")
                        .icon(LucideIcon::Coffee)
                        .style(ButtonStyle::Secondary)
                        .on_click(move |_, _, cx| {
                            v_coffee.update(cx, |app, cx| app.open_coffee(cx));
                        }),
                );

            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(9.))
                .child(source_card)
                .child(update_card)
                .child(diag_card)
                .child(support_card)
        }
    };

    let scroll_id = match app.settings_tab {
        SettingsTab::Graphics => "settings-graphics-scroll",
        SettingsTab::Upscaling => "settings-upscaling-scroll",
        SettingsTab::Gameplay => "settings-gameplay-scroll",
        SettingsTab::System => "settings-system-scroll",
    };

    let v_reset = view.clone();
    let v_save = view.clone();
    let header_actions = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            Button::new("reset-settings", "Restore Defaults")
                .icon(LucideIcon::RotateCcw)
                .style(ButtonStyle::Secondary)
                .disabled(disabled)
                .on_click(move |_, _, cx| {
                    v_reset.update(cx, |app, cx| app.reset_settings(cx));
                }),
        )
        .child(
            Button::new("save-settings", "Save Settings")
                .icon(LucideIcon::Save)
                .style(ButtonStyle::Primary)
                .disabled(disabled)
                .on_click(move |_, _, cx| {
                    v_save.update(cx, |app, cx| app.commit(false, cx));
                }),
        );

    page_frame(t, "settings-page", "Settings", header_actions)
        .child(tab_bar)
        .child(
            div().flex_1().min_h_0().child(
                scroll_area(scroll_id).child(content.pr(px(14.)).pb(px(12.))),
            ),
        )
}

fn control_columns(
    action: impl IntoElement,
    keyboard: impl IntoElement,
    playstation: impl IntoElement,
    xbox: impl IntoElement,
) -> Div {
    div()
        .w_full()
        .h(px(36.))
        .px(px(10.))
        .gap(px(12.))
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(action))
        .child(div().w(px(115.)).child(keyboard))
        .child(div().w(px(203.)).child(playstation))
        .child(div().w(px(147.)).child(xbox))
}

fn controls(app: &Launcher, t: Theme, view: &Entity<Launcher>) -> Stateful<Div> {
    let disabled = app.busy;
    let v_reset = view.clone();
    let v_save = view.clone();
    let actions = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            Button::new("reset-controls", "Restore Defaults")
                .icon(LucideIcon::RotateCcw)
                .style(ButtonStyle::Secondary)
                .disabled(disabled)
                .on_click(move |_, _, cx| {
                    v_reset.update(cx, |app, cx| app.reset_controls(cx));
                }),
        )
        .child(
            Button::new("save-controls", "Save Controls")
                .icon(LucideIcon::Save)
                .style(ButtonStyle::Primary)
                .disabled(disabled)
                .on_click(move |_, _, cx| {
                    v_save.update(cx, |app, cx| app.commit(false, cx));
                }),
        );

    let headings = control_columns(
        medium_text(t, "Action"),
        medium_text(t, "Keyboard"),
        medium_text(t, "DualShock"),
        medium_text(t, "Xbox Controller"),
    )
    .pr(px(24.))
    .bg(t.surface)
    .rounded(t.element_radius());

    let steer = control_columns(
        body_text(t, "Steer"),
        body_text(t, "A / D"),
        div()
            .flex()
            .items_center()
            .gap(px(7.))
            .child(art_box(Some(&app.assets.dualshock_stick), 21., 21.))
            .child(body_text(t, "Left Stick")),
        div()
            .flex()
            .items_center()
            .gap(px(7.))
            .child(art_box(Some(&app.assets.xbox_stick), 21., 21.))
            .child(body_text(t, "Left Stick")),
    );

    let pad_labels: Vec<String> = DEFAULT_PAD.iter().map(|p| p.label.to_owned()).collect();
    let mut list = div().w_full().flex().flex_col().gap(px(2.)).child(steer);

    for (index, input) in DEFAULT_PAD.iter().enumerate() {
        let assigned = app.pad[index];
        let mapped = DEFAULT_PAD
            .iter()
            .position(|p| *p == assigned)
            .unwrap_or(index);
        let v_map = view.clone();
        let select = dropdown_box(
            ("pad-map", index),
            147.,
            pad_labels.clone(),
            Some(mapped),
            disabled,
            move |idx, _, cx| {
                if let Some(&pad) = DEFAULT_PAD.get(idx) {
                    v_map.update(cx, |app, cx| app.map_pad(index, pad, cx));
                }
            },
        );
        list = list.child(control_columns(
            body_text(t, input.action),
            body_text(t, input.key),
            div()
                .flex()
                .items_center()
                .gap(px(7.))
                .child(art_box(Some(&app.assets.dualshock[mapped]), 21., 21.))
                .child(select),
            div()
                .flex()
                .items_center()
                .gap(px(7.))
                .child(art_box(Some(&app.assets.xbox[mapped]), 21., 21.))
                .child(body_text(t, XBOX_LABELS[mapped])),
        ));
    }

    page_frame(t, "controls-page", "Controls", actions)
        .child(headings)
        .child(
            div()
                .flex_1()
                .min_h_0()
                .child(scroll_area("controls-scroll").child(list.pr(px(14.)).pb(px(12.)))),
        )
}

fn save_row(
    app: &Launcher,
    t: Theme,
    view: &Entity<Launcher>,
    slot: &Slot,
    detail: &str,
) -> Div {
    let label = if slot.id == "default" {
        "Use My Progress"
    } else {
        "Use Save"
    };
    let control: AnyElement = if app.selected.id == slot.id {
        Badge::new("Active", Tone::Positive).into_any_element()
    } else {
        let slot_sel = slot.clone();
        let v = view.clone();
        Button::new(SharedString::from(format!("use-save-{}", slot.id)), label)
            .icon(LucideIcon::Check)
            .style(ButtonStyle::Secondary)
            .disabled(app.busy)
            .on_click(move |_, _, cx| {
                let s = slot_sel.clone();
                v.update(cx, |app, cx| app.select_slot(s, cx));
            })
            .into_any_element()
    };

    let mut info = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(3.))
        .child(medium_text(
            t,
            slot.label
                .strip_suffix(" (Built-In)")
                .unwrap_or(&slot.label)
                .to_owned(),
        ));
    if !detail.is_empty() {
        info = info.child(muted_text(t, detail.to_owned()));
    }

    let slot_exp = slot.clone();
    let v_exp = view.clone();
    let export = Button::new(SharedString::from(format!("export-save-{}", slot.id)), "Export…")
        .icon(LucideIcon::Save)
        .style(ButtonStyle::Ghost)
        .disabled(app.busy)
        .on_click(move |_, _, cx| {
            let s = slot_exp.clone();
            v_exp.update(cx, |app, cx| app.export_save(s, cx));
        });

    div()
        .w_full()
        .px(px(16.))
        .py(px(12.))
        .gap(px(12.))
        .bg(t.surface)
        .rounded(t.container_radius())
        .flex()
        .items_center()
        .child(info)
        .child(export)
        .child(control)
}

fn saves(app: &Launcher, t: Theme, view: &Entity<Launcher>) -> Stateful<Div> {
    let mut list = div().w_full().flex().flex_col().gap(px(7.));
    if let Some(slot) = app.slots.iter().find(|slot| slot.id == "default") {
        list = list.child(save_row(
            app,
            t,
            view,
            slot,
            "Start or continue your own game.",
        ));
    }
    list = list.child(div().pt(px(9.)).child(section_heading(t, "Built-In Save")));
    for slot in app.slots.iter().filter(|slot| slot.is_builtin()) {
        list = list.child(save_row(
            app,
            t,
            view,
            slot,
            "All Characters Unlocked · 136 / 136 Skill Checks · 22 / 22 Trophies",
        ));
    }
    let mut imported = app
        .slots
        .iter()
        .filter(|slot| slot.id != "default" && !slot.is_builtin())
        .peekable();
    if imported.peek().is_some() {
        list = list.child(div().pt(px(9.)).child(section_heading(t, "Imported Saves")));
        for slot in imported {
            list = list.child(save_row(app, t, view, slot, ""));
        }
    }

    let v_import = view.clone();
    let import_btn = Button::new("import-save", "Import Save…")
        .icon(LucideIcon::Upload)
        .style(ButtonStyle::Primary)
        .disabled(app.busy)
        .on_click(move |_, _, cx| {
            v_import.update(cx, |app, cx| app.choose(Picker::Save, cx));
        });

    page_frame(t, "saves-page", "Saves", import_btn).child(
        div()
            .flex_1()
            .min_h_0()
            .child(scroll_area("saves-scroll").child(list.pr(px(14.)).pb(px(12.)))),
    )
}

fn trophies(app: &Launcher, t: Theme) -> Stateful<Div> {
    const STATUS_WIDTH: f32 = 102.;
    let valid_slot = app.slots.contains(&app.selected);
    let summary = match &app.trophies.catalog {
        Some(Ok(rows)) if valid_slot => {
            let unlocked = rows
                .iter()
                .filter(|tr| app.trophies.unlocked.contains(&tr.id))
                .count();
            format!("{unlocked} / {} Unlocked", rows.len())
        }
        _ => String::new(),
    };
    let mut summary_el = div()
        .w(px(150.))
        .flex()
        .items_center()
        .justify_end();
    if !summary.is_empty() {
        summary_el = summary_el.child(body_text(t, summary));
    }

    let page = page_frame(t, "trophies-page", "Trophies", summary_el)
        .child(muted_text(t, app.selected.label.clone()));

    if !valid_slot {
        return page
            .child(body_text(t, "This save slot could not be found.").text_color(t.danger));
    }

    match &app.trophies.catalog {
        Some(Ok(rows)) => {
            let headings = div()
                .w_full()
                .h(px(32.))
                .pl(px(10.))
                .pr(px(24.))
                .gap(px(12.))
                .bg(t.surface)
                .rounded(t.element_radius())
                .flex()
                .items_center()
                .child(div().flex_none().w(px(36.)))
                .child(medium_text(t, "Trophy").flex_1())
                .child(medium_text(t, "Tier").w(px(100.)))
                .child(medium_text(t, "Status").w(px(STATUS_WIDTH)));

            let list = div()
                .w_full()
                .flex()
                .flex_col()
                .children(rows.iter().map(|tr| {
                    let unlocked = app.trophies.unlocked.contains(&tr.id);
                    let tier = match tr.tier {
                        Tier::Platinum => "Platinum",
                        Tier::Gold => "Gold",
                        Tier::Silver => "Silver",
                        Tier::Bronze => "Bronze",
                    };
                    let ink = parse_hex_color(tier_color(tr.tier), t.text);
                    let (status, status_icon, status_color) = if unlocked {
                        ("Unlocked", LucideIcon::Check, t.success())
                    } else {
                        ("Locked", LucideIcon::Lock, t.muted)
                    };
                    div()
                        .w_full()
                        .px(px(10.))
                        .py(px(6.))
                        .gap(px(12.))
                        .flex()
                        .items_center()
                        .child(
                            art_box(tr.icon.as_ref(), 36., 36.)
                                .opacity(if unlocked { 1.0 } else { 0.5 }),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(3.))
                                .child(medium_text(t, tr.name.clone()))
                                .child(muted_text(t, tr.detail.clone())),
                        )
                        .child(body_text(t, tier).text_color(ink).w(px(100.)))
                        .child(
                            div()
                                .w(px(STATUS_WIDTH))
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .child(Icon::from(status_icon).draw(15., status_color))
                                .child(body_text(t, status).text_color(status_color)),
                        )
                }));

            page.child(headings).child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(scroll_area("trophies-scroll").child(list.pr(px(14.)).pb(px(12.)))),
            )
        }
        Some(Err(error)) => page
            .child(body_text(t, "Could Not Load Trophies").text_color(t.danger))
            .child(muted_text(t, error.clone())),
        None => page.child(muted_text(t, "Loading Trophies…")),
    }
}
