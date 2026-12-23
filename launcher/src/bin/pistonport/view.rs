use std::sync::Arc;

use rune::{
    Align, Cx, Edge, El, Icon, Image, ImageCache, Spring, SpringPair, SurfaceFit,
    Transition, col, el, row, text,
};

use crate::astryx::{self, Cell, Kit, Tab, Table, TableColumn, TableStyle, Tone, WindowButtons};
use crate::kit::{self as ui, Placement};

use crate::icons;
use crate::profile::{
    ANISOTROPIES, ANTI_ALIASINGS, COMPAT_MODES, FOV_SCALES, GLYPH_STYLES, LANGUAGES, MODES, Preset, RATES, SHADOW_SIZES, SIZES,
    Slot,
};
use crate::trophy_data::{Tier, tier_color};
use crate::{
    App, DEFAULT_PAD, KEY_CHOICES, Message, Page, Picker, SettingsTab, ToastNotice, UNBOUND_PAD,
};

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

pub struct Artwork {
    pub cache: Arc<ImageCache>,
    pub cover: Option<Image>,
    icon: Image,
    dualshock_stick: Image,
    xbox_stick: Image,
    dualshock: [Image; 15],
    xbox: [Image; 15],
}

impl Artwork {
    pub fn load(cache: Arc<ImageCache>) -> Self {
        Self {
            icon: cache.load(ICON),
            dualshock_stick: cache.load(DUALSHOCK_STICK),
            xbox_stick: cache.load(XBOX_STICK),
            dualshock: DUALSHOCK_ART.map(|bytes| cache.load(bytes)),
            xbox: XBOX_ART.map(|bytes| cache.load(bytes)),
            cover: None,
            cache,
        }
    }
}

fn enter_only(transition: Transition) -> Transition {
    transition.springs(SpringPair::new(Spring::new(0.2, 0.0), Spring::NONE))
}

fn body(kit: &Kit, value: impl Into<String>) -> El {
    text(value).font(kit.ty.ui).color(kit.c.text_base)
}

fn muted(kit: &Kit, value: impl Into<String>) -> El {
    text(value).font(kit.ty.ui).color(kit.c.text_muted)
}

fn medium(kit: &Kit, value: &str) -> El {
    text(value).font(kit.ty.ui_medium).color(kit.c.text_base)
}

fn section_header(kit: &Kit, title: &str) -> El {
    astryx::section(kit, title, None).pb(4.0)
}

fn art(image: Option<&Image>, width: f32, height: f32) -> El {
    let area = el().size(width, height);
    if let Some(image) = image {
        area.pixels_fit(image.pixels(), SurfaceFit::Fit)
    } else {
        area
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ButtonVariant {
    Contrast,
    Neutral,
    GhostMuted,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ControlSize {
    Regular,
    Large,
}

#[allow(clippy::too_many_arguments)]
fn piston_button(
    kit: &Kit,
    key: impl Into<String>,
    label: impl Into<String>,
    glyph: Option<&'static Icon>,
    variant: ButtonVariant,
    size: ControlSize,
    disabled: bool,
    on_press: ui::Press<App>,
) -> El {
    let astryx_variant = match variant {
        ButtonVariant::Contrast => ui::Variant::Primary,
        ButtonVariant::Neutral => ui::Variant::Secondary,
        ButtonVariant::GhostMuted => ui::Variant::Ghost,
    };
    let astryx_size = match size {
        ControlSize::Regular => ui::Size::Regular,
        ControlSize::Large => ui::Size::Large,
    };
    ui::button(
        kit,
        key,
        label,
        glyph,
        astryx_variant,
        astryx_size,
        disabled,
        on_press,
    )
}

#[allow(clippy::too_many_arguments)]
fn piston_icon_button(
    kit: &Kit,
    key: impl Into<String>,
    label: impl Into<String>,
    glyph: &'static Icon,
    neutral: bool,
    danger_hover: bool,
    size: ControlSize,
    on_press: impl Fn(&mut App, &mut rune::Tx) + 'static,
) -> El {
    let astryx_size = match size {
        ControlSize::Regular => ui::Size::Regular,
        ControlSize::Large => ui::Size::Large,
    };
    ui::icon_button(
        kit,
        key,
        label,
        glyph,
        neutral,
        danger_hover,
        astryx_size,
        on_press,
    )
}

fn action(
    kit: &Kit,
    key: &str,
    label: &str,
    glyph: &'static Icon,
    message: Option<Message>,
    variant: ButtonVariant,
) -> El {
    let disabled = message.is_none();
    let cb: ui::Press<App> = message.map(|m| {
        let f: ui::Handler<App> =
            Box::new(move |app: &mut App, tx| app.update(m.clone(), tx));
        f
    });
    piston_button(kit, key, label, Some(glyph), variant, ControlSize::Large, disabled, cb)
}

/// A destination in the title bar.
fn nav_button(kit: &Kit, key: &str, label: &str, glyph: &'static Icon, message: Option<Message>, variant: ButtonVariant) -> El {
    let disabled = message.is_none();
    let cb: ui::Press<App> =
        message.map(|m| Box::new(move |app: &mut App, tx: &mut rune::Tx| app.update(m.clone(), tx)) as ui::Handler<App>);
    piston_button(kit, key, label, Some(glyph), variant, ControlSize::Regular, disabled, cb)
}

fn caption(kit: &Kit, key: &str, label: &str, glyph: &'static Icon, message: Message) -> El {
    let danger = matches!(message, Message::Close);
    let muted_icon = matches!(message, Message::OpenCoffee);
    piston_icon_button(
        kit,
        key,
        label,
        glyph,
        !muted_icon,
        danger,
        ControlSize::Regular,
        move |app: &mut App, tx| app.update(message.clone(), tx),
    )
}

pub fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = ui::theme();
    let mut overlays = Vec::new();
    let assets = app.assets.as_ref();
    let mut brand = row()
        .gap(8.0)
        .center_y()
        .window_drag()
        .child(art(assets.map(|a| &a.icon), 26.0, 26.0))
        .child(text("PistonPort").font(kit.subheading).color(kit.c.text_strong))
        .child(muted(kit, concat!("v", env!("CARGO_PKG_VERSION"))));
    if let Some(Ok(update)) = &app.update_info
        && update.available
    {
        let url = update.url.clone();
        let asset_url = update.asset_url.clone();
        let pill_label = if app.installing_update { "Updating…".to_owned() } else { format!("Update {}", update.tag) };
        let pill = piston_button(
            kit,
            "header-update-pill",
            pill_label,
            Some(&icons::UPLOAD),
            ButtonVariant::Contrast,
            ControlSize::Regular,
            app.installing_update,
            Some(Box::new(move |app: &mut App, tx| {
                if app.page == Page::Settings && app.settings_tab == SettingsTab::System {
                    app.update(Message::InstallUpdate(asset_url.clone(), url.clone()), tx);
                } else {
                    app.page = Page::Settings;
                    app.settings_tab = SettingsTab::System;
                    app.menu = None;
                }
            })),
        )
        .transition(Transition::scale(0.92).combined(Transition::opacity()));
        brand = brand.child(pill.ml(6.0));
    }
    let nav = (app.page != Page::Welcome).then(|| {
        let tabs = [
            ("Garage", "garage", &icons::FLAG, Page::Garage),
            ("Settings", "settings", &icons::SETTINGS, Page::Settings),
            ("Controls", "controls", &icons::GAMEPAD, Page::Controls),
            ("Saves", "saves", &icons::SAVE, Page::Saves),
            ("Trophies", "trophies", &icons::TROPHY, Page::Trophies),
        ];
        row().key("navigation").gap(4.0).children(tabs.into_iter().map(|(label, key, glyph, page)| {
            let variant = if app.page == page { ButtonVariant::Neutral } else { ButtonVariant::GhostMuted };
            nav_button(kit, key, label, glyph, Some(Message::Page(page)), variant)
        }))
    });
    // The window buttons are the launcher's own: Rune doesn't minimize a borderless window.
    let window_buttons = vec![
        caption(kit, "buy-coffee", "Buy Me a Coffee", &icons::COFFEE, Message::OpenCoffee),
        caption(kit, "minimize", "Minimize", &icons::MINUS, Message::Minimize),
        caption(kit, "close", "Close", &icons::CLOSE, Message::Close),
    ];
    let header = astryx::title_bar::<App>(
        kit,
        brand,
        nav,
        window_buttons,
        WindowButtons { minimize: false, maximize: false, close: false },
    )
    .key("header");
    let page = match app.page {
        Page::Welcome => welcome(app, kit),
        Page::Garage => garage(app, kit),
        Page::Saves => saves(app, kit),
        Page::Settings => settings(app, kit, &mut overlays),
        Page::Controls => controls(app, kit, &mut overlays),
        Page::Trophies => trophies(app, kit),
    };
    let mut shell = col()
        .key("shell")
        .w_full()
        .h_full()
        .fill(kit.c.page)
        .items_stretch()
        .child(header)
        .child(page);
    if app.page != Page::Welcome {
        shell = shell.child(footer(app, kit));
    }
    if let Some(notice) = &app.toast {
        let footer_clearance = if app.page == Page::Welcome { 0.0 } else { FOOTER_HEIGHT };
        overlays.push(astryx::toast_stack_above(vec![toast_card(app, kit, notice)], footer_clearance));
    }
    astryx::root(shell, overlays)
}

fn toast_card(app: &App, kit: &Kit, notice: &ToastNotice) -> El {
    let id = notice.id;
    let tone = if notice.error { Tone::Error } else { Tone::Success };
    let mut toast = astryx::Toast::new(&format!("toast-{id}"), tone, notice.detail.clone().unwrap_or_default())
        .title(notice.title.clone())
        .on_close(kit, move |app: &mut App| {
            if app.toast.as_ref().is_some_and(|t| t.id == id) {
                app.toast = None;
            }
        });
    if notice.crash_action && !app.busy {
        toast = toast.action(kit, "Copy Crash Report", move |app: &mut App, tx| {
            app.toast = None;
            app.update(Message::CopyCrashReport, tx);
        });
    }
    toast.build(kit).transition(Transition::move_edge(Edge::Bottom)).motion(Spring::new(0.28, 0.0))
}

fn source_actions(app: &App, kit: &Kit) -> El {
    row()
        .gap(8.0)
        .center_y()
        .child(action(
            kit,
            "pick-pkg",
            "Choose PKG…",
            &icons::PACKAGE,
            (!app.busy).then_some(Message::Pick(Picker::Package)),
            ButtonVariant::Contrast,
        ))
        .child(action(
            kit,
            "pick-folder",
            "Choose Folder…",
            &icons::FOLDER,
            (!app.busy).then_some(Message::Pick(Picker::Folder)),
            ButtonVariant::Neutral,
        ))
}

fn welcome(app: &App, kit: &Kit) -> El {
    if app.busy {
        let label = if app.status.is_empty() { "Loading Cars 3: Driven to Win…" } else { &app.status };
        return col()
            .key("welcome-page")
            .grow(1.0)
            .min_h(0.0)
            .center()
            .gap(14.0)
            .child(ui::loader(kit, "welcome-loader", 28.0))
            .child(muted(kit, label));
    }
    astryx::empty_page(
        kit,
        "welcome-page",
        &icons::PACKAGE,
        "Choose Your Game Source",
        "Select a playable PS4 PKG or the folder containing eboot.bin.",
        Some(source_actions(app, kit).mt(8.0)),
    )
}

fn garage(app: &App, kit: &Kit) -> El {
    let page = el()
        .key("garage-page")
        .grow(1.0)
        .min_h(0.0)
        .fill(kit.c.bg_base)
        .transition(Transition::none());
    let Some(cover) = app.assets.as_ref().and_then(|a| a.cover.as_ref()) else {
        return page;
    };
    let stage = el()
        .key("garage-backdrop-stage")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .dissolve()
        .child(
            el().key(format!("garage-bg-{}", app.backdrop_seq))
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .pixels_fit(cover.pixels(), SurfaceFit::Fill)
                .surface_anchor(Align::Center, Align::End)
                .transition(Transition::opacity())
                .motion(Spring::new(0.65, 0.0)),
        );
    page.child(stage)
}

fn footer(app: &App, kit: &Kit) -> El {
    let status = col()
        .min_w(0.0)
        .gap(3.0)
        .child(body(kit, &app.status).color(if app.error { kit.c.danger.fg } else { kit.c.text_base }))
        .child(text(format!(
            "{}  ·  {}  ·  {}  ·  Vulkan",
            SIZES.iter().find(|c| c.0 == app.settings.size).map_or(app.settings.size.as_str(), |c| c.1),
            app.settings.rate,
            app.settings.mode
        )).font(kit.ty.small).color(kit.c.text_muted));
    let play_action = if app.playing {
        let label = if app.stopping { "Stopping…" } else { "Stop" };
        ui::button(
            kit,
            "footer-play-action",
            label,
            Some(&icons::STOP),
            ui::Variant::Destructive,
            ui::Size::Large,
            false,
            (!app.stopping).then(|| {
                let f: ui::Handler<App> =
                    Box::new(|app: &mut App, tx| app.update(Message::StopGame, tx));
                f
            }),
        )
    } else {
        action(kit, "footer-play-action", "Play", &icons::PLAY, (!app.busy).then_some(Message::Play), ButtonVariant::Contrast)
    }
    .w(124.0)
    .transition(Transition::none());
    astryx::status_bar(kit, status, vec![play_action]).key("footer").min_h(FOOTER_HEIGHT)
}

/// The footer's height, which toasts keep clear of.
const FOOTER_HEIGHT: f32 = 64.0;

#[allow(clippy::too_many_arguments)]
fn selection<T: Clone + 'static>(
    key: &str,
    title: &str,
    current: &str,
    options: Vec<(T, String)>,
    width: f32,
    placement: Placement,
    app: &App,
    kit: &Kit,
    overlays: &mut Vec<El>,
    choose: impl Fn(T) -> Message + Clone + 'static,
) -> El {
    let labels: Vec<_> = options.iter().map(|(_, label)| label.clone()).collect();
    let toggle = key.to_owned();
    let min_menu_w = if key == "save-slot" {
        365.0
    } else if matches!(key, "gpu-adapter" | "display-monitor") {
        280.0
    } else if matches!(key, "compat-mode" | "render-resolution") {
        215.0
    } else {
        width.max(160.0)
    };
    ui::select(
        kit,
        key,
        title,
        current,
        &labels,
        width,
        min_menu_w,
        placement,
        app.busy,
        app.menu.as_deref() == Some(key),
        move |app: &mut App| {
            app.menu = (app.menu.as_ref() != Some(&toggle)).then(|| toggle.clone());
        },
        |app: &mut App| app.menu = None,
        move |app: &mut App, label, tx| {
            app.menu = None;
            if let Some((choice, _)) = options.iter().find(|(_, name)| name == label) {
                app.update(choose(choice.clone()), tx);
            }
        },
        overlays,
    )
}

fn page_frame(kit: &Kit, key: &str, title: &str, subtitle: &str, actions: El) -> El {
    col()
        .key(key.to_owned())
        .grow(1.0)
        .min_h(0.0)
        .fill(kit.c.page)
        .items_stretch()
        .gap(16.0)
        .px(astryx::layout::PAGE_INSET)
        .pt(20.0)
        .transition(enter_only(Transition::offset(0.0, 8.0).combined(Transition::opacity())))
        .child(astryx::page_header(kit, title, subtitle, vec![actions]))
}

fn setting_row(kit: &Kit, label: &str, control: El) -> El {
    astryx::field_row(kit, label, "", control).key(format!("row-{label}"))
}

fn toggle_switch(
    kit: &Kit,
    key: &str,
    label: &str,
    checked: bool,
    active: bool,
    on_toggle: impl Fn(&mut App, &mut rune::Tx) + 'static,
) -> El {
    ui::switch(kit, key, label, checked, !active, on_toggle)
}

fn preset_button(kit: &Kit, key: &str, label: &str, preset: Preset, active: bool) -> El {
    piston_button(
        kit,
        key,
        label,
        None,
        ButtonVariant::Neutral,
        ControlSize::Regular,
        !active,
        active.then(|| {
            let f: ui::Handler<App> =
                Box::new(move |app: &mut App, tx| app.update(Message::Preset(preset), tx));
            f
        }),
    )
}

fn settings(app: &App, kit: &Kit, overlays: &mut Vec<El>) -> El {
    use crate::profile::Choice;
    let cfg = &app.settings;
    let active = !app.busy;
    let field =
        |key, title, current, options, layers: &mut Vec<El>, changed: fn(Choice) -> Message| {
            selection(
                key,
                title,
                current,
                options,
                172.0,
                Placement::BottomEnd,
                app,
                kit,
                layers,
                changed,
            )
        };

    let has_update = matches!(&app.update_info, Some(Ok(info)) if info.available);
    let group_tabs = [SettingsTab::Graphics, SettingsTab::Upscaling, SettingsTab::Gameplay, SettingsTab::System];
    let mut system_tab = Tab::new("Source & Updates");
    if has_update {
        system_tab = system_tab.count(1);
    }
    let tab_items = vec![Tab::new("Display & Graphics"), Tab::new("Upscaling & Hardware"), Tab::new("Gameplay & Audio"), system_tab];
    let current_tab = group_tabs.iter().position(|tab| *tab == app.settings_tab).unwrap_or(0);
    let tab_bar = astryx::tabs(kit, "settings-group-tabs", "Settings groups", tab_items, current_tab, move |app: &mut App, i| {
        app.settings_tab = group_tabs[i];
        app.menu = None;
    });

    let content = match app.settings_tab {
        SettingsTab::Graphics => {
            let mode = field(
                "display-mode",
                "Display Mode",
                cfg.mode.1,
                MODES.iter().map(|c| (*c, c.1.into())).collect(),
                overlays,
                Message::Mode,
            );
            let rate = field(
                "frame-limit",
                "Frame Rate Limit",
                cfg.rate.1,
                RATES.iter().map(|c| (*c, c.1.into())).collect(),
                overlays,
                Message::Rate,
            );
            let resolution = SIZES
                .iter()
                .find(|c| c.0 == cfg.size)
                .map_or(cfg.size.as_str(), |c| c.1);
            let size = selection(
                "render-resolution",
                "Render Resolution",
                resolution,
                SIZES.iter().map(|c| (c.0.to_owned(), c.1.into())).collect(),
                172.0,
                Placement::BottomEnd,
                app,
                kit,
                overlays,
                Message::Size,
            );
            let shadow = field(
                "shadow-resolution",
                "Shadow Resolution",
                cfg.shadow.1,
                SHADOW_SIZES.iter().map(|c| (*c, c.1.into())).collect(),
                overlays,
                Message::Shadow,
            );
            let anisotropy = field(
                "anisotropy",
                "Anisotropic Filtering",
                cfg.anisotropy.1,
                ANISOTROPIES.iter().map(|c| (*c, c.1.into())).collect(),
                overlays,
                Message::Anisotropy,
            );
            let anti_aliasing = field(
                "anti-aliasing",
                "Anti-Aliasing",
                cfg.anti_aliasing.1,
                ANTI_ALIASINGS.iter().map(|c| (*c, c.1.into())).collect(),
                overlays,
                Message::AntiAliasing,
            );
            let presets = astryx::action_card(
                kit,
                "presets",
                "Quick Presets",
                "",
                vec![
                    preset_button(kit, "preset-handheld", "Handheld (720p)", Preset::Handheld, active),
                    preset_button(kit, "preset-balanced", "Balanced (1080p)", Preset::Balanced, active),
                    preset_button(kit, "preset-high-refresh", "High Refresh (1440p)", Preset::HighRefresh, active),
                    preset_button(kit, "preset-ultra", "Ultra (4K)", Preset::Ultra, active),
                ],
            );
            let left = col()
                .grow(1.0)
                .min_w(0.0)
                .gap(6.0)
                .child(section_header(kit, "Display"))
                .child(setting_row(kit, "Display Mode", mode))
                .child(setting_row(kit, "Render Resolution", size))
                .child(setting_row(kit, "Frame Rate Limit", rate))
                .child(setting_row(
                    kit,
                    "Vertical Sync (VSync)",
                    toggle_switch(
                        kit,
                        "vsync",
                        "Vertical Sync (VSync)",
                        cfg.vsync,
                        active,
                        |app, tx| app.update(Message::Vsync(!app.settings.vsync), tx),
                    ),
                ));
            let right = col()
                .grow(1.0)
                .min_w(0.0)
                .gap(6.0)
                .child(section_header(kit, "Rendering Quality"))
                .child(setting_row(kit, "Shadow Resolution", shadow))
                .child(setting_row(kit, "Anti-Aliasing", anti_aliasing))
                .child(setting_row(kit, "Anisotropic Filtering", anisotropy))
                .child(setting_row(
                    kit,
                    "Force High LOD",
                    toggle_switch(
                        kit,
                        "high-lod",
                        "Force High LOD",
                        cfg.high_lod,
                        active,
                        |app, tx| app.update(Message::HighLod(!app.settings.high_lod), tx),
                    ),
                ))
                .child(setting_row(
                    kit,
                    "Motion Blur",
                    toggle_switch(
                        kit,
                        "motion-blur",
                        "Motion Blur",
                        cfg.motion_blur,
                        active,
                        |app, tx| app.update(Message::MotionBlur(!app.settings.motion_blur), tx),
                    ),
                ))
                .child(setting_row(
                    kit,
                    "Bloom",
                    toggle_switch(
                        kit,
                        "bloom",
                        "Bloom",
                        cfg.bloom,
                        active,
                        |app, tx| app.update(Message::Bloom(!app.settings.bloom), tx),
                    ),
                ));
            col()
                .key("settings-graphics-content")
                .w_full()
                .gap(16.0)
                .child(presets.key("presets-card"))
                .child(
                    row()
                        .key("graphics-columns")
                        .w_full()
                        .gap(24.0)
                        .child(left.key("graphics-left"))
                        .child(ui::v_divider(kit).key("graphics-col-divider"))
                        .child(right.key("graphics-right")),
                )
        }
        SettingsTab::Upscaling => {
            let compat = field(
                "compat-mode",
                "GPU Compatibility",
                cfg.compat.1,
                COMPAT_MODES.iter().map(|c| (*c, c.1.into())).collect(),
                overlays,
                Message::Compat,
            );
            let mut gpu_options = vec![("auto".to_owned(), "Auto".to_owned())];
            for (id, name) in &app.hardware.gpus {
                gpu_options.push((id.clone(), format!("#{id}: {name}")));
            }
            let gpu_current = gpu_options
                .iter()
                .find(|(id, _)| id == &cfg.gpu_id)
                .map(|(_, label)| label.clone())
                .unwrap_or_else(|| format!("#{}", cfg.gpu_id));
            let gpu = selection(
                "gpu-adapter",
                "GPU Adapter",
                &gpu_current,
                gpu_options,
                172.0,
                Placement::BottomEnd,
                app,
                kit,
                overlays,
                Message::Gpu,
            );
            let mut monitor_options = vec![(String::new(), "Primary Display".to_owned())];
            for (id, label) in &app.hardware.monitors {
                monitor_options.push((id.clone(), label.clone()));
            }
            let monitor_current = monitor_options
                .iter()
                .find(|(id, _)| id == &cfg.monitor)
                .map(|(_, label)| label.clone())
                .unwrap_or_else(|| format!("Display {}", cfg.monitor));
            let monitor = selection(
                "display-monitor",
                "Monitor",
                &monitor_current,
                monitor_options,
                172.0,
                Placement::BottomEnd,
                app,
                kit,
                overlays,
                Message::Monitor,
            );
            let rcas_strength = selection(
                "rcas-strength",
                "RCAS Strength",
                &format!("{}%", cfg.rcas_strength),
                (0..=100)
                    .step_by(5)
                    .map(|value| (value, format!("{value}%")))
                    .collect(),
                100.0,
                Placement::BottomEnd,
                app,
                kit,
                overlays,
                Message::RcasStrength,
            );
            let left = col()
                .grow(1.0)
                .min_w(0.0)
                .gap(6.0)
                .child(section_header(kit, "Upscaling & Shaders"))
                .child(setting_row(
                    kit,
                    "FSR 1 Upscaling",
                    toggle_switch(
                        kit,
                        "fsr1",
                        "FSR 1 Upscaling",
                        cfg.fsr1,
                        active,
                        |app, tx| app.update(Message::Fsr1(!app.settings.fsr1), tx),
                    ),
                ))
                .child(setting_row(
                    kit,
                    "RCAS Sharpening",
                    toggle_switch(
                        kit,
                        "rcas",
                        "RCAS Sharpening",
                        cfg.rcas,
                        active,
                        |app, tx| app.update(Message::Rcas(!app.settings.rcas), tx),
                    ),
                ))
                .child(setting_row(kit, "RCAS Strength", rcas_strength))
                .child(setting_row(
                    kit,
                    "Async Shaders",
                    toggle_switch(
                        kit,
                        "async-shaders",
                        "Async Shaders",
                        cfg.async_shaders,
                        active,
                        |app, tx| app.update(Message::AsyncShaders(!app.settings.async_shaders), tx),
                    ),
                ));
            let right = col()
                .grow(1.0)
                .min_w(0.0)
                .gap(6.0)
                .child(section_header(kit, "Hardware & Compatibility"))
                .child(setting_row(kit, "GPU Adapter", gpu))
                .child(setting_row(kit, "Monitor", monitor))
                .child(setting_row(kit, "GPU Compatibility", compat));
            row()
                .key("settings-upscaling-content")
                .w_full()
                .gap(24.0)
                .child(left.key("upscaling-left"))
                .child(ui::v_divider(kit).key("upscaling-col-divider"))
                .child(right.key("upscaling-right"))
        }
        SettingsTab::Gameplay => {
            let fov = field(
                "fov-scale",
                "Camera FOV",
                cfg.fov.1,
                FOV_SCALES.iter().map(|c| (*c, c.1.into())).collect(),
                overlays,
                Message::Fov,
            );
            let vibration = selection(
                "vibration",
                "Controller Vibration",
                &format!("{}%", cfg.vibration),
                (0..=100)
                    .step_by(10)
                    .map(|value| (value, format!("{value}%")))
                    .collect(),
                100.0,
                Placement::BottomEnd,
                app,
                kit,
                overlays,
                Message::Vibration,
            );
            let buttons = field(
                "glyph-style",
                "Button Icons",
                cfg.glyph_style.1,
                GLYPH_STYLES.iter().map(|c| (*c, c.1.into())).collect(),
                overlays,
                Message::GlyphStyle,
            );
            let volume = selection(
                "volume",
                "Master Volume",
                &format!("{}%", cfg.volume),
                (0..=200)
                    .step_by(5)
                    .map(|value| (value, format!("{value}%")))
                    .collect(),
                100.0,
                Placement::BottomEnd,
                app,
                kit,
                overlays,
                Message::Volume,
            );
            let language = field(
                "game-language",
                "Game Language",
                cfg.language.1,
                LANGUAGES.iter().map(|c| (*c, c.1.into())).collect(),
                overlays,
                Message::Language,
            );
            let left = col()
                .grow(1.0)
                .min_w(0.0)
                .gap(6.0)
                .child(section_header(kit, "Camera & HUD"))
                .child(setting_row(kit, "Camera FOV", fov))
                .child(setting_row(
                    kit,
                    "Skip Intro Logos",
                    toggle_switch(
                        kit,
                        "skip-intro",
                        "Skip Intro Logos",
                        cfg.skip_intro,
                        active,
                        |app, tx| app.update(Message::SkipIntro(!app.settings.skip_intro), tx),
                    ),
                ))
                .child(setting_row(
                    kit,
                    "Show Frame Rate",
                    toggle_switch(
                        kit,
                        "show-fps",
                        "Show Frame Rate",
                        cfg.fps,
                        active,
                        |app, tx| app.update(Message::Fps(!app.settings.fps), tx),
                    ),
                ))
                .child(setting_row(
                    kit,
                    "Show Keyboard Hints",
                    toggle_switch(
                        kit,
                        "show-keyboard-hints",
                        "Show Keyboard Hints",
                        cfg.keyboard_hints,
                        active,
                        |app, tx| {
                            app.update(Message::KeyboardHints(!app.settings.keyboard_hints), tx)
                        },
                    ),
                ));
            let right = col()
                .grow(1.0)
                .min_w(0.0)
                .gap(6.0)
                .child(section_header(kit, "Controller, Audio & Language"))
                .child(setting_row(kit, "Button Icons", buttons))
                .child(setting_row(kit, "Controller Vibration", vibration))
                .child(setting_row(kit, "Master Volume", volume))
                .child(setting_row(kit, "Game Language", language));
            row()
                .key("settings-gameplay-content")
                .w_full()
                .gap(24.0)
                .child(left.key("gameplay-left"))
                .child(ui::v_divider(kit).key("gameplay-col-divider"))
                .child(right.key("gameplay-right"))
        }
        SettingsTab::System => {
            let identity = app
                .game_identity
                .as_ref()
                .filter(|(path, _)| path == app.source.text.trim())
                .map(|(_, identity)| muted(kit, identity).key("game-identity"));
            let source = ui::text_input(
                kit,
                "game-source",
                &app.source,
                "Game Source",
                "Choose a playable PKG or extracted game folder",
                !active,
                |app: &mut App| &mut app.source,
                |app: &mut App, _| app.dirty(),
            )
            .grow(1.0)
            .min_w(0.0);
            let source_card = astryx::card(
                kit,
                "source",
                col()
                    .w_full()
                    .gap(8.0)
                    .padding(4.0)
                    .child(
                        row()
                            .justify_between()
                            .center_y()
                            .child(medium(kit, "Game Source"))
                            .children(identity),
                    )
                    .child(row().center_y().gap(8.0).child(source).child(source_actions(app, kit))),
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
                    Some(Err(err)) => (
                        "Update Check Unavailable".to_owned(),
                        err.clone(),
                        None,
                    ),
                    None => (
                        format!("Installed Version: v{}", env!("CARGO_PKG_VERSION")),
                        "Check GitHub Releases for new PistonPort updates.".to_owned(),
                        None,
                    ),
                }
            };
            let mut update_actions = row().gap(8.0).center_y();
            if let Some((asset_url, fallback_url)) = download_target {
                update_actions = update_actions.child(action(
                    kit,
                    "download-update",
                    "Update Now",
                    &icons::UPLOAD,
                    (!app.busy && !app.installing_update)
                        .then_some(Message::InstallUpdate(asset_url, fallback_url)),
                    ButtonVariant::Contrast,
                ));
            }
            update_actions = update_actions.child(action(
                kit,
                "check-update",
                if app.checking_update {
                    "Checking…"
                } else {
                    "Check for Updates"
                },
                &icons::RESET,
                (!app.checking_update && !app.installing_update).then_some(Message::CheckUpdate),
                ButtonVariant::Neutral,
            ));
            let update_card = astryx::action_card(kit, "update", &update_title, &update_detail, vec![update_actions]);

            let diag_card = astryx::action_card(
                kit,
                "diagnostics",
                "Diagnostics & Crash Reports",
                "Open native-last.log or copy system specs, settings, and crash details to clipboard.",
                vec![
                    action(kit, "open-log", "Open Log", &icons::FOLDER, Some(Message::OpenLog), ButtonVariant::Neutral),
                    action(
                        kit,
                        "copy-report",
                        "Copy Crash Report",
                        &icons::PACKAGE,
                        active.then_some(Message::CopyCrashReport),
                        ButtonVariant::Neutral,
                    ),
                ],
            );

            let support_card = astryx::action_card(
                kit,
                "support",
                "Support PistonPort",
                "Enjoying Cars 3: Driven to Win on PC? Support ongoing development and updates.",
                vec![action(kit, "support-coffee", "Buy Me a Coffee", &icons::COFFEE, Some(Message::OpenCoffee), ButtonVariant::Neutral)],
            );

            col()
                .key("settings-system-content")
                .w_full()
                .gap(12.0)
                .child(source_card.key("source-card"))
                .child(update_card.key("update-card"))
                .child(diag_card.key("diag-card"))
                .child(support_card.key("support-card"))
        }
    };

    let scroll_key = match app.settings_tab {
        SettingsTab::Graphics => "settings-graphics-scroll",
        SettingsTab::Upscaling => "settings-upscaling-scroll",
        SettingsTab::Gameplay => "settings-gameplay-scroll",
        SettingsTab::System => "settings-system-scroll",
    };
    let header_actions = row()
        .gap(8.0)
        .child(action(
            kit,
            "reset-settings",
            "Restore Defaults",
            &icons::RESET,
            active.then_some(Message::ResetSettings),
            ButtonVariant::Neutral,
        ))
        .child(action(
            kit,
            "save-settings",
            "Save Settings",
            &icons::SAVE,
            active.then_some(Message::Save),
            ButtonVariant::Contrast,
        ));
    page_frame(kit, "settings-page", "Settings", "", header_actions)
        .child(tab_bar)
        .child(
            scroll(kit, scroll_key, content.pb(12.0)).transition(enter_only(
                Transition::offset(0.0, 8.0).combined(Transition::opacity()),
            )),
        )
}

fn scroll(kit: &Kit, key: &str, content: El) -> El {
    ui::scroll_area(kit, key, content)
}

fn control_columns(action: El, keyboard: El, playstation: El, xbox: El) -> El {
    row()
        .w_full()
        .center_y()
        .h(35.0)
        .gap(12.0)
        .px(10.0)
        .child(el().grow(1.0).min_w(0.0).child(action))
        .child(el().w(144.0).child(keyboard))
        .child(el().w(182.0).child(playstation))
        .child(el().w(182.0).child(xbox))
}

fn controls(app: &App, kit: &Kit, overlays: &mut Vec<El>) -> El {
    let active = !app.busy;
    let actions = row()
        .gap(8.0)
        .child(action(
            kit,
            "reset-controls",
            "Restore Defaults",
            &icons::RESET,
            active.then_some(Message::Reset),
            ButtonVariant::Neutral,
        ))
        .child(action(
            kit,
            "save-controls",
            "Save Controls",
            &icons::SAVE,
            active.then_some(Message::Save),
            ButtonVariant::Contrast,
        ));
    let headings = control_columns(
        medium(kit, "Action"),
        medium(kit, "Keyboard"),
        medium(kit, "DualShock"),
        medium(kit, "Xbox Controller"),
    )
    .pr(24.0)
    .fill(kit.c.layer_01)
    .radius(kit.radius.sm);
    let key_options: Vec<(String, String)> = KEY_CHOICES
        .iter()
        .map(|(k, _)| ((*k).to_owned(), (*k).to_owned()))
        .collect();
    let steer_key_options: Vec<(String, String)> = key_options
        .iter()
        .filter(|(k, _)| k != "Unbound")
        .cloned()
        .collect();
    let steer_left_select = selection(
        "key-steer-l",
        "Steer Left",
        &app.key_steer_left,
        steer_key_options.clone(),
        132.0,
        Placement::BottomStart,
        app,
        kit,
        overlays,
        |key| Message::MapSteerKey(false, key),
    );
    let steer_right_select = selection(
        "key-steer-r",
        "Steer Right",
        &app.key_steer_right,
        steer_key_options,
        132.0,
        Placement::BottomStart,
        app,
        kit,
        overlays,
        |key| Message::MapSteerKey(true, key),
    );
    let steer_left = control_columns(
        body(kit, "Steer Left"),
        steer_left_select,
        row()
            .gap(7.0)
            .center_y()
            .child(art(
                app.assets.as_ref().map(|a| &a.dualshock_stick),
                21.0,
                21.0,
            ))
            .child(body(kit, "Left Stick")),
        row()
            .gap(7.0)
            .center_y()
            .child(art(app.assets.as_ref().map(|a| &a.xbox_stick), 21.0, 21.0))
            .child(body(kit, "Left Stick")),
    )
    .key("control-steer-l");
    let steer_right = control_columns(
        body(kit, "Steer Right"),
        steer_right_select,
        row()
            .gap(7.0)
            .center_y()
            .child(art(
                app.assets.as_ref().map(|a| &a.dualshock_stick),
                21.0,
                21.0,
            ))
            .child(body(kit, "Left Stick")),
        row()
            .gap(7.0)
            .center_y()
            .child(art(app.assets.as_ref().map(|a| &a.xbox_stick), 21.0, 21.0))
            .child(body(kit, "Left Stick")),
    )
    .key("control-steer-r");
    let mut list = col().w_full().child(steer_left).child(steer_right);
    for (index, input) in DEFAULT_PAD.iter().enumerate() {
        let assigned = app.pad[index];
        let is_unbound = assigned == UNBOUND_PAD;
        let mapped = DEFAULT_PAD
            .iter()
            .position(|p| *p == assigned);
        let dualshock = mapped.and_then(|m| app.assets.as_ref().map(|a| &a.dualshock[m]));
        let xbox = mapped.and_then(|m| app.assets.as_ref().map(|a| &a.xbox[m]));
        let key_select = selection(
            &format!("key-{}", input.virtual_button),
            input.action,
            &app.key_map[index],
            key_options.clone(),
            132.0,
            Placement::BottomStart,
            app,
            kit,
            overlays,
            move |key| Message::MapKey(index, key),
        );
        let mut pad_options: Vec<(crate::Pad, String)> =
            DEFAULT_PAD.iter().map(|p| (*p, p.label.into())).collect();
        pad_options.push((UNBOUND_PAD, "Unbound".into()));
        let select = selection(
            &format!("pad-{}", input.virtual_button),
            input.action,
            assigned.label,
            pad_options,
            142.0,
            Placement::BottomStart,
            app,
            kit,
            overlays,
            move |pad| Message::Map(index, pad),
        );
        let mut xbox_options: Vec<(crate::Pad, String)> = DEFAULT_PAD
            .iter()
            .enumerate()
            .map(|(i, p)| (*p, XBOX_LABELS[i].into()))
            .collect();
        xbox_options.push((UNBOUND_PAD, "Unbound".into()));
        let xbox_label = if is_unbound {
            "Unbound"
        } else {
            XBOX_LABELS[mapped.unwrap_or(index)]
        };
        let xbox_select = selection(
            &format!("xbox-{}", input.virtual_button),
            input.action,
            xbox_label,
            xbox_options,
            142.0,
            Placement::BottomStart,
            app,
            kit,
            overlays,
            move |pad| Message::Map(index, pad),
        );
        list = list.child(
            control_columns(
                body(kit, input.action),
                key_select,
                row()
                    .gap(7.0)
                    .center_y()
                    .child(art(dualshock, 21.0, 21.0))
                    .child(select),
                row()
                    .gap(7.0)
                    .center_y()
                    .child(art(xbox, 21.0, 21.0))
                    .child(xbox_select),
            )
            .key(input.virtual_button),
        );
    }
    page_frame(kit, "controls-page", "Controls", "", actions)
        .child(headings)
        .child(scroll(kit, "controls-scroll", list.pr(14.0)))
}

fn save_row(app: &App, kit: &Kit, slot: &Slot, detail: &str) -> El {
    let label = if slot.id == "default" {
        "Use My Progress"
    } else {
        "Use Save"
    };
    let control = if app.selected.id == slot.id {
        row()
            .key(format!("active-save-{}", slot.id))
            .center_y()
            .child(ui::active_badge(kit, "Active"))
            .transition(enter_only(
                Transition::scale(0.94).combined(Transition::opacity()),
            ))
    } else {
        action(
            kit,
            &format!("use-save-{}", slot.id),
            label,
            &icons::CHECK,
            (!app.busy).then_some(Message::SelectSlot(slot.clone())),
            ButtonVariant::Neutral,
        )
        .transition(enter_only(
            Transition::scale(0.94).combined(Transition::opacity()),
        ))
    };
    let title = slot.label.strip_suffix(" (Built-In)").unwrap_or(&slot.label);
    let export = action(
        kit,
        &format!("export-save-{}", slot.id),
        "Export…",
        &icons::SAVE,
        (!app.busy).then_some(Message::ExportSave(slot.clone())),
        ButtonVariant::GhostMuted,
    );
    astryx::action_card(kit, &format!("save-row-{}", slot.id), title, detail, vec![export, control])
        .transition(Transition::offset(0.0, 6.0).combined(Transition::opacity()))
}

fn saves(app: &App, kit: &Kit) -> El {
    let mut list = col().w_full().gap(8.0);
    if let Some(slot) = app.slots.iter().find(|slot| slot.id == "default") {
        list = list.child(save_row(app, kit, slot, "Start or continue your own game."));
    }
    list = list.child(astryx::section(kit, "Built-In Save", None).pt(12.0).key("saves-builtin"));
    for slot in app.slots.iter().filter(|slot| slot.is_builtin()) {
        list = list.child(save_row(
            app,
            kit,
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
        list = list.child(astryx::section(kit, "Imported Saves", None).pt(12.0).key("saves-imported"));
        for slot in imported {
            list = list.child(save_row(app, kit, slot, ""));
        }
    }
    page_frame(
        kit,
        "saves-page",
        "Saves",
        "",
        action(
            kit,
            "import-save",
            "Import Save…",
            &icons::UPLOAD,
            (!app.busy).then_some(Message::Pick(Picker::Save)),
            ButtonVariant::Contrast,
        ),
    )
    .child(scroll(kit, "saves-scroll", list))
}

fn trophies(app: &App, kit: &Kit) -> El {
    const STATUS_WIDTH: f32 = 102.0;
    let valid_slot = app.slots.contains(&app.selected);
    let summary = match &app.trophies.catalog {
        Some(Ok(rows)) if valid_slot => {
            let unlocked = rows
                .iter()
                .filter(|t| app.trophies.unlocked.contains(&t.id))
                .count();
            format!("{unlocked} / {} Unlocked", rows.len())
        }
        _ => String::new(),
    };
    let mut summary_el = row().w(150.0).justify_end().center_y();
    if !summary.is_empty() {
        summary_el = summary_el.child(
            body(kit, summary)
                .key("trophies-summary")
                .transition(Transition::none()),
        );
    }
    let page = page_frame(kit, "trophies-page", "Trophies", &app.selected.label, summary_el);
    if !valid_slot {
        return page.child(body(kit, "This save slot could not be found.").color(kit.c.danger.fg));
    }
    match &app.trophies.catalog {
        Some(Ok(_)) => {
            let mut style = TableStyle::from_kit(kit);
            style.row_height = 52.0;
            let table = Table::new(
                |app: &App| &app.trophy_table,
                |app: &mut App| &mut app.trophy_table,
                |app: &App| app.trophies.catalog.as_ref().and_then(|c| c.as_ref().ok()).map_or(0, Vec::len),
                |app: &App, i| app.trophies.catalog.as_ref().and_then(|c| c.as_ref().ok()).map_or("".into(), |rows| rows[i].id.to_string().into()),
            )
            .style(style)
            .column(TableColumn::new("icon", "").width(56.0))
            .column(TableColumn::new("trophy", "Trophy").flex(1.0))
            .column(TableColumn::new("tier", "Tier").width(100.0))
            .column(TableColumn::new("status", "Status").width(STATUS_WIDTH))
            .cell(move |app: &App, i, column| {
                let Some(t) = app.trophies.catalog.as_ref().and_then(|c| c.as_ref().ok()).and_then(|rows| rows.get(i)) else {
                    return Cell::text("");
                };
                let unlocked = app.trophies.unlocked.contains(&t.id);
                let k = ui::theme();
                // Each tier's own metal colour: data, not theme.
                let ink = rune::color::hex(tier_color(t.tier)).unwrap_or(k.c.text_base);
                match column {
                    "icon" => Cell::el(
                        match &t.icon {
                            Some(image) => art(Some(image), 36.0, 36.0),
                            // A game without trophy art gets the tier's trophy glyph.
                            None => el()
                                .size(36.0, 36.0)
                                .center()
                                .radius(k.radius.md)
                                .fill(k.c.layer_02)
                                .child(rune::icon(&icons::TROPHY, 18.0).color(ink).a11y_hidden()),
                        }
                        .opacity(if unlocked { 1.0 } else { 0.5 }),
                    ),
                    "trophy" => Cell::el(
                        col().min_w(0.0).gap(3.0).child(medium(k, &t.name)).child(muted(k, &t.detail).truncate()),
                    ),
                    "tier" => {
                        let tier = match t.tier {
                            Tier::Platinum => "Platinum",
                            Tier::Gold => "Gold",
                            Tier::Silver => "Silver",
                            Tier::Bronze => "Bronze",
                        };
                        Cell::el(body(k, tier).color(ink))
                    }
                    _ => Cell::el(if unlocked {
                        astryx::status_badge(k, &icons::CHECK, "Unlocked", Some(k.c.success))
                    } else {
                        astryx::status_badge(k, &icons::LOCK, "Locked", None)
                    }),
                }
            })
            .build(app, kit);
            page.child(el().w_full().grow(1.0).min_h(0.0).pb(16.0).child(table).transition(enter_only(
                Transition::offset(0.0, 8.0).combined(Transition::opacity()),
            )))
        }
        Some(Err(error)) => page
            .child(body(kit, "Could Not Load Trophies").color(kit.c.danger.fg))
            .child(muted(kit, error)),
        None => page.child(muted(kit, "Loading Trophies…")),
    }
}
