//! Modern DPI-aware settings window built with `eframe` (`egui`).

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Key, Layout, Modifiers, Pos2,
    Rect, RichText, Sense, Stroke, Vec2, style::StyleModifier,
};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::audio::MicMonitor;
use crate::config::{self, Config};
use crate::i18n::{self, Lang, Strings, UI_LANGUAGE_OPTIONS};
use crate::{audio, single_instance, transcriber, tray};

const VERSION: &str = env!("CARGO_PKG_VERSION");

const MODELS: &[&str] = &[
    "tiny",
    "base",
    "small",
    "medium",
    "large-v3",
    "large-v3-turbo",
];

const COMPUTES: &[&str] = &["int8", "float16", "int8_float16"];
const SPEECH_LANGS: &[(&str, &str)] = &[
    ("auto", "auto"),
    ("ru", "ru · Русский"),
    ("uk", "uk · Українська"),
    ("be", "be · Беларуская"),
    ("kk", "kk · Қазақша"),
    ("uz", "uz · Oʻzbekcha"),
    ("en", "en · English"),
    ("de", "de · Deutsch"),
    ("fr", "fr · Français"),
    ("es", "es · Español"),
    ("it", "it · Italiano"),
    ("pl", "pl · Polski"),
    ("pt", "pt · Português"),
    ("nl", "nl · Nederlands"),
    ("cs", "cs · Čeština"),
    ("ro", "ro · Română"),
];

const MOD_KEYS: &[(&str, &str)] = &[
    ("ctrl", "Ctrl"),
    ("win", "Win"),
    ("alt", "Alt"),
    ("shift", "Shift"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Recognition,
    Text,
    Control,
    System,
}

impl Page {
    fn all() -> &'static [Page] {
        &[Page::Recognition, Page::Text, Page::Control, Page::System]
    }

    fn title(self, s: &Strings) -> &'static str {
        match self {
            Page::Recognition => s.title_recognition,
            Page::Text => s.title_text,
            Page::Control => s.title_control,
            Page::System => s.title_system,
        }
    }

    fn nav_label(self, s: &Strings) -> &'static str {
        match self {
            Page::Recognition => s.nav_recognition,
            Page::Text => s.nav_text,
            Page::Control => s.nav_control,
            Page::System => s.nav_system,
        }
    }

    fn subtitle(self, s: &Strings) -> &'static str {
        match self {
            Page::Recognition => s.sub_recognition,
            Page::Text => s.sub_text,
            Page::Control => s.sub_control,
            Page::System => s.sub_system,
        }
    }
}

#[derive(Clone, Copy)]
struct Palette {
    is_dark: bool,
    bg_app: Color32,
    bg_sidebar: Color32,
    bg_card: Color32,
    bg_input: Color32,
    bg_hover: Color32,
    border: Color32,
    text: Color32,
    muted: Color32,
    faint: Color32,
    accent: Color32,
    accent_hover: Color32,
    accent_soft: Color32,
    track_off: Color32,
    success: Color32,
    success_soft: Color32,
    warning: Color32,
    warning_soft: Color32,
    danger: Color32,
}

impl Palette {
    fn dark() -> Self {
        Self {
            is_dark: true,
            bg_app: Color32::from_rgb(0x0F, 0x11, 0x17),
            bg_sidebar: Color32::from_rgb(0x14, 0x17, 0x20),
            bg_card: Color32::from_rgb(0x1A, 0x1E, 0x2B),
            bg_input: Color32::from_rgb(0x11, 0x14, 0x1D),
            bg_hover: Color32::from_rgb(0x23, 0x28, 0x38),
            border: Color32::from_rgb(0x2A, 0x30, 0x42),
            text: Color32::from_rgb(0xF1, 0xF5, 0xF9),
            muted: Color32::from_rgb(0x94, 0xA3, 0xB8),
            faint: Color32::from_rgb(0x64, 0x74, 0x8B),
            accent: Color32::from_rgb(0x63, 0x66, 0xF1),
            accent_hover: Color32::from_rgb(0x75, 0x78, 0xF7),
            accent_soft: Color32::from_rgb(0x25, 0x27, 0x46),
            track_off: Color32::from_rgb(0x33, 0x41, 0x55),
            success: Color32::from_rgb(0x10, 0xB9, 0x81),
            success_soft: Color32::from_rgb(0x11, 0x2C, 0x25),
            warning: Color32::from_rgb(0xF5, 0x9E, 0x0B),
            warning_soft: Color32::from_rgb(0x2D, 0x23, 0x12),
            danger: Color32::from_rgb(0xEF, 0x44, 0x44),
        }
    }

    fn light() -> Self {
        Self {
            is_dark: false,
            bg_app: Color32::from_rgb(0xF8, 0xFA, 0xFC),
            bg_sidebar: Color32::WHITE,
            bg_card: Color32::WHITE,
            bg_input: Color32::from_rgb(0xF1, 0xF5, 0xF9),
            bg_hover: Color32::from_rgb(0xF1, 0xF5, 0xF9),
            border: Color32::from_rgb(0xE2, 0xE8, 0xF0),
            text: Color32::from_rgb(0x0F, 0x17, 0x2A),
            muted: Color32::from_rgb(0x64, 0x74, 0x8B),
            faint: Color32::from_rgb(0x94, 0xA3, 0xB8),
            accent: Color32::from_rgb(0x5B, 0x4E, 0xE9),
            accent_hover: Color32::from_rgb(0x4A, 0x3E, 0xD4),
            accent_soft: Color32::from_rgb(0xEE, 0xEB, 0xFC),
            track_off: Color32::from_rgb(0xCB, 0xD5, 0xE1),
            success: Color32::from_rgb(0x05, 0x96, 0x69),
            success_soft: Color32::from_rgb(0xEC, 0xFD, 0xF5),
            warning: Color32::from_rgb(0xD9, 0x77, 0x06),
            warning_soft: Color32::from_rgb(0xFF, 0xFB, 0xEB),
            danger: Color32::from_rgb(0xDC, 0x26, 0x26),
        }
    }
}

#[derive(Clone, Default)]
struct DownloadState {
    model: String,
    active: bool,
    downloaded: u64,
    total: Option<u64>,
    error: Option<String>,
}

struct SettingsApp {
    page: Page,
    cfg: Config,
    saved_cfg: Config,
    lang_choice: String,
    mic_choice: String,
    mics: Vec<String>,
    autostart: bool,
    saved_autostart: bool,
    saved_until: Option<Instant>,
    model_ready: bool,
    last_status_poll: Instant,
    last_window_lang: Option<Lang>,
    mic_monitor: Option<MicMonitor>,
    mic_error: Option<String>,
    download: Arc<Mutex<DownloadState>>,
}

impl SettingsApp {
    fn new() -> Self {
        let cfg = config::load();
        let mics = audio::list_input_devices();
        let lang_choice = if cfg.language.is_empty() {
            "auto".to_string()
        } else {
            cfg.language.clone()
        };
        let mic_choice = if !cfg.input_device.is_empty() && mics.contains(&cfg.input_device) {
            cfg.input_device.clone()
        } else {
            String::new()
        };
        let autostart = config::autostart_enabled();

        Self {
            page: Page::Recognition,
            saved_cfg: cfg.clone(),
            cfg,
            lang_choice,
            mic_choice,
            mics,
            autostart,
            saved_autostart: autostart,
            saved_until: None,
            model_ready: single_instance::is_model_ready_flag(),
            last_status_poll: Instant::now(),
            last_window_lang: None,
            mic_monitor: None,
            mic_error: None,
            download: Arc::new(Mutex::new(DownloadState::default())),
        }
    }

    fn palette(&self) -> Palette {
        if self.cfg.theme.eq_ignore_ascii_case("light") {
            Palette::light()
        } else {
            Palette::dark()
        }
    }

    fn resolved_lang(&self) -> Lang {
        Lang::resolve(&self.cfg.ui_language)
    }

    fn sync_derived_fields(&mut self) {
        self.cfg.language = if self.lang_choice == "auto" {
            String::new()
        } else {
            self.lang_choice.clone()
        };
        self.cfg.input_device = self.mic_choice.clone();
        if self.cfg.hotkey_mods.is_empty() {
            self.cfg.hotkey_mods = vec!["ctrl".to_string(), "win".to_string()];
        }
    }

    fn has_unsaved_changes(&mut self) -> bool {
        self.sync_derived_fields();
        self.cfg != self.saved_cfg || self.autostart != self.saved_autostart
    }

    fn save(&mut self) {
        self.sync_derived_fields();
        let _ = config::save(&self.cfg);
        config::set_autostart(self.autostart);
        self.saved_cfg = self.cfg.clone();
        self.saved_autostart = self.autostart;
        tray::signal_config_reload();
        self.saved_until = Some(Instant::now() + Duration::from_millis(2500));
    }

    fn reset_unsaved(&mut self) {
        self.cfg = self.saved_cfg.clone();
        self.autostart = self.saved_autostart;
        self.lang_choice = if self.cfg.language.is_empty() {
            "auto".to_string()
        } else {
            self.cfg.language.clone()
        };
        self.mic_choice =
            if !self.cfg.input_device.is_empty() && self.mics.contains(&self.cfg.input_device) {
                self.cfg.input_device.clone()
            } else {
                String::new()
            };
    }

    fn start_model_download(&self, model: String) {
        {
            let mut st = self.download.lock().unwrap();
            if st.active {
                return;
            }
            *st = DownloadState {
                model: model.clone(),
                active: true,
                downloaded: 0,
                total: None,
                error: None,
            };
        }

        let dl = Arc::clone(&self.download);
        std::thread::Builder::new()
            .name("openwispr-ui-dl".to_string())
            .spawn(move || {
                let res = transcriber::ensure_model_downloaded_with_progress(&model, |done, total| {
                    if let Ok(mut st) = dl.lock() {
                        st.downloaded = done;
                        st.total = total;
                    }
                });
                if let Ok(mut st) = dl.lock() {
                    st.active = false;
                    if let Err(err) = res {
                        st.error = Some(err);
                    }
                }
            })
            .ok();
    }
}

fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for path in [
        "C:\\Windows\\Fonts\\segoeui.ttf",
        "C:\\Windows\\Fonts\\arial.ttf",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(
                "win_ui".to_owned(),
                std::sync::Arc::new(egui::FontData::from_owned(bytes)),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "win_ui".to_owned());
            break;
        }
    }
    ctx.set_fonts(fonts);
}

fn apply_theme(ctx: &egui::Context, p: Palette) {
    let mut visuals = if p.is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    visuals.panel_fill = p.bg_app;
    visuals.window_fill = p.bg_card;
    visuals.window_stroke = Stroke::new(1.0, p.border);
    visuals.window_corner_radius = CornerRadius::same(6);
    visuals.menu_corner_radius = CornerRadius::same(5);
    visuals.extreme_bg_color = p.bg_input;
    visuals.faint_bg_color = p.bg_hover;
    visuals.override_text_color = Some(p.text);
    visuals.selection.bg_fill = p.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0, p.accent);

    let r = CornerRadius::same(5);
    visuals.widgets.noninteractive.bg_fill = p.bg_card;
    visuals.widgets.noninteractive.weak_bg_fill = p.bg_card;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    visuals.widgets.noninteractive.corner_radius = r;

    visuals.widgets.inactive.bg_fill = p.bg_input;
    visuals.widgets.inactive.weak_bg_fill = p.bg_input;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text);
    visuals.widgets.inactive.corner_radius = r;

    visuals.widgets.hovered.bg_fill = p.bg_hover;
    visuals.widgets.hovered.weak_bg_fill = p.bg_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, p.accent);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, p.text);
    visuals.widgets.hovered.corner_radius = r;

    visuals.widgets.active.bg_fill = p.accent_soft;
    visuals.widgets.active.weak_bg_fill = p.accent_soft;
    visuals.widgets.active.bg_stroke = Stroke::new(1.2, p.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, p.text);
    visuals.widgets.active.corner_radius = r;

    ctx.set_visuals(visuals);
}

fn draw_brand_badge(ui: &mut egui::Ui, p: Palette) {
    let size = Vec2::splat(34.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(5), p.accent);
    let c = rect.center();
    let white = Color32::WHITE;
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(c.x, c.y - 3.0), Vec2::new(8.0, 14.0)),
        CornerRadius::same(4),
        white,
    );
    painter.line_segment(
        [Pos2::new(c.x, c.y + 5.0), Pos2::new(c.x, c.y + 10.0)],
        Stroke::new(2.0, white),
    );
    painter.line_segment(
        [
            Pos2::new(c.x - 5.0, c.y + 10.0),
            Pos2::new(c.x + 5.0, c.y + 10.0),
        ],
        Stroke::new(2.0, white),
    );
}

fn draw_nav_icon(painter: &egui::Painter, center: Pos2, page: Page, color: Color32) {
    let s = Stroke::new(1.6, color);
    match page {
        Page::Recognition => {
            painter.rect_stroke(
                Rect::from_center_size(Pos2::new(center.x, center.y - 2.0), Vec2::new(6.0, 9.0)),
                CornerRadius::same(3),
                s,
                egui::StrokeKind::Middle,
            );
            painter.line_segment(
                [Pos2::new(center.x, center.y + 3.0), Pos2::new(center.x, center.y + 7.0)],
                s,
            );
            painter.line_segment(
                [
                    Pos2::new(center.x - 4.0, center.y + 7.0),
                    Pos2::new(center.x + 4.0, center.y + 7.0),
                ],
                s,
            );
        }
        Page::Text => {
            painter.rect_stroke(
                Rect::from_center_size(center, Vec2::splat(13.0)),
                CornerRadius::same(2),
                s,
                egui::StrokeKind::Middle,
            );
            painter.line_segment(
                [
                    Pos2::new(center.x - 4.0, center.y - 2.5),
                    Pos2::new(center.x + 4.0, center.y - 2.5),
                ],
                s,
            );
            painter.line_segment(
                [
                    Pos2::new(center.x, center.y - 2.5),
                    Pos2::new(center.x, center.y + 4.0),
                ],
                s,
            );
        }
        Page::Control => {
            painter.rect_stroke(
                Rect::from_center_size(center, Vec2::new(15.0, 10.0)),
                CornerRadius::same(2),
                s,
                egui::StrokeKind::Middle,
            );
            for dx in [-4.0_f32, 0.0, 4.0] {
                painter.circle_filled(Pos2::new(center.x + dx, center.y - 1.5), 1.1, color);
            }
            painter.line_segment(
                [
                    Pos2::new(center.x - 4.0, center.y + 2.5),
                    Pos2::new(center.x + 4.0, center.y + 2.5),
                ],
                s,
            );
        }
        Page::System => {
            painter.circle_stroke(center, 5.2, s);
            painter.circle_filled(center, 2.0, color);
        }
    }
}

fn draw_chevron_icon(ui: &egui::Ui, rect: Rect, visuals: &egui::style::WidgetVisuals, is_open: bool) {
    let c = rect.center();
    let dx = 4.0_f32;
    let dy = 2.2_f32;
    let stroke = Stroke::new(1.6, visuals.fg_stroke.color);
    let pts = if is_open {
        [
            Pos2::new(c.x - dx, c.y + dy),
            Pos2::new(c.x, c.y - dy),
            Pos2::new(c.x + dx, c.y + dy),
        ]
    } else {
        [
            Pos2::new(c.x - dx, c.y - dy),
            Pos2::new(c.x, c.y + dy),
            Pos2::new(c.x + dx, c.y - dy),
        ]
    };
    ui.painter().line_segment([pts[0], pts[1]], stroke);
    ui.painter().line_segment([pts[1], pts[2]], stroke);
}

fn select_row(ui: &mut egui::Ui, p: Palette, selected: bool, label: &str) -> bool {
    let desired = Vec2::new(ui.available_width().max(120.0), 28.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    if ui.is_rect_visible(rect) {
        let bg = if selected {
            p.accent_soft
        } else if resp.hovered() {
            p.bg_hover
        } else {
            Color32::TRANSPARENT
        };
        if bg != Color32::TRANSPARENT {
            ui.painter().rect_filled(rect, CornerRadius::same(4), bg);
        }
        let text_col = if selected { p.accent } else { p.text };
        let text_rect = Rect::from_min_max(
            Pos2::new(rect.left() + 10.0, rect.top()),
            Pos2::new(rect.right() - 24.0, rect.bottom()),
        );
        ui.painter().with_clip_rect(text_rect).text(
            Pos2::new(rect.left() + 10.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(13.0),
            text_col,
        );
        if selected {
            ui.painter().text(
                Pos2::new(rect.right() - 10.0, rect.center().y),
                Align2::RIGHT_CENTER,
                "✓",
                FontId::proportional(12.5),
                p.accent,
            );
        }
    }
    resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

fn custom_select<T: PartialEq + Clone>(
    ui: &mut egui::Ui,
    p: Palette,
    id: &str,
    width: f32,
    current: &mut T,
    selected_label: &str,
    items: impl IntoIterator<Item = (T, String)>,
) -> egui::Response {
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = Vec2::new(10.0, 6.0);
        let popup_mod = StyleModifier::new(move |style| {
            style.spacing.item_spacing = Vec2::new(0.0, 2.0);
            style.visuals.widgets.noninteractive.bg_fill = p.bg_card;
            style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
            style.visuals.menu_corner_radius = CornerRadius::same(5);
        });

        let ir = egui::ComboBox::from_id_salt(id)
            .width(width)
            .height(300.0)
            .truncate()
            .selected_text(RichText::new(selected_label).size(13.0).color(p.text))
            .icon(draw_chevron_icon)
            .popup_style(popup_mod)
            .show_ui(ui, |ui| {
                ui.set_min_width((width - 8.0).max(110.0));
                for (val, label) in items {
                    let is_sel = *current == val;
                    if select_row(ui, p, is_sel, &label) {
                        *current = val;
                    }
                }
            });
        ir.response.on_hover_cursor(CursorIcon::PointingHand)
    })
    .inner
}

fn toggle_switch(ui: &mut egui::Ui, p: Palette, on: &mut bool) -> egui::Response {
    let desired_size = Vec2::new(42.0, 22.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let how_on = ui.ctx().animate_bool_responsive(response.id, *on);
        let fill = if *on { p.accent } else { p.track_off };
        let radius = rect.height() * 0.5;
        ui.painter().rect_filled(rect, radius, fill);
        let circle_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
        ui.painter().circle_filled(
            Pos2::new(circle_x, rect.center().y),
            radius - 3.0,
            Color32::WHITE,
        );
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

fn styled_button(
    ui: &mut egui::Ui,
    text: impl Into<String>,
    fg: Color32,
    fill: Color32,
    stroke: Stroke,
    radius: u8,
    min_size: Vec2,
    bold: bool,
) -> egui::Response {
    let mut rt = RichText::new(text.into()).size(12.5).color(fg);
    if bold {
        rt = rt.strong();
    }
    let btn = egui::Button::new(rt)
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(radius))
        .min_size(min_size);
    ui.add(btn).on_hover_cursor(CursorIcon::PointingHand)
}

fn card(ui: &mut egui::Ui, p: Palette, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(p.bg_card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(18, 16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
    ui.add_space(12.0);
}

fn setting_row(
    ui: &mut egui::Ui,
    p: Palette,
    title: &str,
    hint: &str,
    control_width: f32,
    add_control: impl FnOnce(&mut egui::Ui),
) {
    let total_w = ui.available_width();
    let min_text_w = 200.0;
    let gap = 16.0;

    if total_w < control_width + min_text_w + gap {
        // Narrow viewport fallback: stack vertically so text never clips or overlaps.
        ui.vertical(|ui| {
            ui.set_width(total_w);
            ui.add(egui::Label::new(RichText::new(title).strong().size(13.5).color(p.text)).wrap());
            if !hint.is_empty() {
                ui.add_space(2.0);
                ui.add(egui::Label::new(RichText::new(hint).size(11.5).color(p.muted)).wrap());
            }
            ui.add_space(8.0);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                add_control(ui);
            });
        });
    } else {
        let left_w = (total_w - control_width - gap).max(min_text_w);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(left_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(left_w);
                    ui.add(
                        egui::Label::new(RichText::new(title).strong().size(13.5).color(p.text))
                            .wrap(),
                    );
                    if !hint.is_empty() {
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(RichText::new(hint).size(11.5).color(p.muted)).wrap(),
                        );
                    }
                },
            );
            ui.add_space(gap);
            ui.allocate_ui_with_layout(
                Vec2::new(control_width, 0.0),
                Layout::top_down(Align::Max),
                |ui| {
                    add_control(ui);
                },
            );
        });
    }
}

fn row_divider(ui: &mut egui::Ui, p: Palette) {
    ui.add_space(10.0);
    let rect = ui.available_rect_before_wrap();
    let y = rect.top();
    ui.painter().line_segment(
        [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
        Stroke::new(1.0, p.border),
    );
    ui.add_space(10.0);
}

fn status_pill(ui: &mut egui::Ui, text: &str, fg: Color32, bg: Color32) -> egui::Response {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(9, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.5).strong().color(fg));
        })
        .response
}

fn selectable_card(
    ui: &mut egui::Ui,
    p: Palette,
    selected: bool,
    title: &str,
    desc: &str,
) -> bool {
    let bg = if selected { p.accent_soft } else { p.bg_input };
    let stroke = if selected {
        Stroke::new(1.4, p.accent)
    } else {
        Stroke::new(1.0, p.border)
    };
    let resp = egui::Frame::new()
        .fill(bg)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                if selected {
                    ui.painter().circle_filled(dot_rect.center(), 7.0, p.accent);
                    ui.painter()
                        .circle_filled(dot_rect.center(), 2.8, Color32::WHITE);
                } else {
                    ui.painter()
                        .circle_stroke(dot_rect.center(), 6.5, Stroke::new(1.5, p.muted));
                }
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new(title).strong().size(13.0).color(p.text));
                    ui.label(RichText::new(desc).size(11.5).color(p.muted));
                });
            });
        })
        .response;
    ui.interact(resp.rect, resp.id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .clicked()
}

fn progress_bar(ui: &mut egui::Ui, p: Palette, fraction: f32, fill_color: Color32) {
    let desired = Vec2::new(ui.available_width(), 7.0);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(3), p.track_off);
        let f = fraction.clamp(0.0, 1.0);
        if f > 0.0 {
            let filled = Rect::from_min_max(
                rect.min,
                Pos2::new(rect.left() + rect.width() * f, rect.bottom()),
            );
            ui.painter()
                .rect_filled(filled, CornerRadius::same(3), fill_color);
        }
    }
}

fn format_bytes(bytes: u64) -> String {
    let mb = bytes as f64 / (1024.0 * 1024.0);
    if mb >= 1000.0 {
        format!("{:.2} GB", mb / 1024.0)
    } else {
        format!("{:.0} MB", mb)
    }
}

fn open_in_explorer(path: &std::path::Path) {
    let _ = std::process::Command::new("explorer.exe").arg(path).spawn();
}

impl eframe::App for SettingsApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.last_status_poll.elapsed() >= Duration::from_millis(800) {
            self.model_ready = single_instance::is_model_ready_flag();
            self.last_status_poll = Instant::now();
        }
        ui.ctx().request_repaint_after(Duration::from_millis(800));

        // Keyboard shortcuts: Ctrl+S saves
        if ui.ctx().input_mut(|i| i.consume_key(Modifiers::CTRL, Key::S)) {
            self.save();
        }

        let lang = self.resolved_lang();
        let s = i18n::strings(lang);
        if self.last_window_lang != Some(lang) {
            self.last_window_lang = Some(lang);
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Title(s.window_title.to_string()));
        }

        let p = self.palette();
        apply_theme(ui.ctx(), p);

        // Sidebar
        egui::Panel::left("sidebar")
            .exact_size(224.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(p.bg_sidebar)
                    .stroke(Stroke::new(1.0, p.border))
                    .inner_margin(egui::Margin::symmetric(14, 18)),
            )
            .show(ui, |ui| {
                // Brand block
                ui.horizontal(|ui| {
                    draw_brand_badge(ui, p);
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("OpenWispr").strong().size(16.0).color(p.text));
                        ui.label(RichText::new(s.brand_subtitle).size(11.5).color(p.muted));
                    });
                });

                ui.add_space(18.0);

                // Navigation items
                for &pg in Page::all() {
                    let active = self.page == pg;
                    let fill = if active {
                        p.accent_soft
                    } else {
                        Color32::TRANSPARENT
                    };
                    let fg = if active { p.accent } else { p.muted };

                    let (rect, resp) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 38.0),
                        Sense::click(),
                    );
                    if resp.hovered() && !active {
                        ui.painter()
                            .rect_filled(rect, CornerRadius::same(5), p.bg_hover);
                    } else if active {
                        ui.painter().rect_filled(rect, CornerRadius::same(5), fill);
                    }

                    let icon_center = Pos2::new(rect.left() + 18.0, rect.center().y);
                    draw_nav_icon(ui.painter(), icon_center, pg, fg);

                    ui.painter().text(
                        Pos2::new(rect.left() + 36.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        pg.nav_label(s),
                        FontId::proportional(13.5),
                        if active { p.text } else { p.muted },
                    );

                    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        if self.page != pg {
                            self.mic_monitor = None;
                            self.page = pg;
                        }
                    }
                    ui.add_space(4.0);
                }

                // Pinned bottom block in bottom_up order (no outer ui.vertical!):
                // bottom -> version; above it -> UI Language select; above it -> Theme toggle.
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    ui.label(RichText::new(format!("v{VERSION}")).size(11.0).color(p.faint));

                    ui.add_space(6.0);

                    let selected_ui_lang_label = if self.cfg.ui_language == "auto"
                        || self.cfg.ui_language.is_empty()
                    {
                        lang.auto_label().to_string()
                    } else {
                        UI_LANGUAGE_OPTIONS
                            .iter()
                            .find(|(code, _)| *code == self.cfg.ui_language)
                            .map(|(_, label)| (*label).to_string())
                            .unwrap_or_else(|| self.cfg.ui_language.clone())
                    };

                    let lang_items = UI_LANGUAGE_OPTIONS.iter().map(|&(code, label)| {
                        let display = if code == "auto" {
                            lang.auto_label().to_string()
                        } else {
                            label.to_string()
                        };
                        (code.to_string(), display)
                    });

                    custom_select(
                        ui,
                        p,
                        "ui_language_sidebar",
                        ui.available_width(),
                        &mut self.cfg.ui_language,
                        &selected_ui_lang_label,
                        lang_items,
                    )
                    .on_hover_text(s.ui_lang_label);

                    ui.add_space(6.0);

                    let theme_label = if p.is_dark {
                        s.theme_to_light
                    } else {
                        s.theme_to_dark
                    };
                    if styled_button(
                        ui,
                        theme_label,
                        p.text,
                        p.bg_input,
                        Stroke::new(1.0, p.border),
                        5,
                        Vec2::new(ui.available_width(), 32.0),
                        false,
                    )
                    .clicked()
                    {
                        self.cfg.theme = if p.is_dark {
                            "light".to_string()
                        } else {
                            "dark".to_string()
                        };
                    }
                });
            });

        // Footer bar
        let dirty = self.has_unsaved_changes();
        egui::Panel::bottom("footer")
            .frame(
                egui::Frame::new()
                    .fill(p.bg_sidebar)
                    .stroke(Stroke::new(1.0, p.border))
                    .inner_margin(egui::Margin::symmetric(24, 12)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(until) = self.saved_until {
                        if Instant::now() < until {
                            status_pill(ui, s.status_saved, p.success, p.success_soft);
                            ui.ctx().request_repaint_after(Duration::from_millis(200));
                        } else {
                            self.saved_until = None;
                        }
                    } else if dirty {
                        status_pill(ui, s.status_unsaved, p.warning, p.warning_soft);
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if styled_button(
                            ui,
                            s.btn_close,
                            p.muted,
                            p.bg_input,
                            Stroke::new(1.0, p.border),
                            5,
                            Vec2::new(96.0, 34.0),
                            false,
                        )
                        .clicked()
                        {
                            self.mic_monitor = None;
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }

                        ui.add_space(8.0);

                        let save_resp = styled_button(
                            ui,
                            s.btn_save,
                            Color32::WHITE,
                            if dirty { p.accent } else { p.accent_hover },
                            Stroke::NONE,
                            5,
                            Vec2::new(112.0, 34.0),
                            true,
                        )
                        .on_hover_text("Ctrl+S");
                        if save_resp.clicked() {
                            self.save();
                        }

                        if dirty {
                            ui.add_space(8.0);
                            if styled_button(
                                ui,
                                s.btn_reset,
                                p.muted,
                                Color32::TRANSPARENT,
                                Stroke::NONE,
                                5,
                                Vec2::new(84.0, 34.0),
                                false,
                            )
                            .clicked()
                            {
                                self.reset_unsaved();
                            }
                        }
                    });
                });
            });

        // Main content
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg_app).inner_margin(egui::Margin::symmetric(26, 20)))
            .show(ui, |ui| {
                // Header row: page title on left, live engine status pill on right (wraps when narrow)
                let avail_hdr = ui.available_width();
                let (dot_col, bg_col, status_txt) = if self.model_ready {
                    (p.success, p.success_soft, s.model_active)
                } else {
                    (p.warning, p.warning_soft, s.model_loading_short)
                };
                let hk = MOD_KEYS
                    .iter()
                    .filter(|(k, _)| self.cfg.hotkey_mods.iter().any(|m| m == k))
                    .map(|(_, l)| *l)
                    .collect::<Vec<_>>()
                    .join("+");
                let pill_text = format!("● {status_txt} · {hk}");

                if avail_hdr < 470.0 {
                    ui.vertical(|ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(self.page.title(s))
                                    .strong()
                                    .size(22.0)
                                    .color(p.text),
                            )
                            .wrap(),
                        );
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(self.page.subtitle(s)).size(12.5).color(p.muted),
                            )
                            .wrap(),
                        );
                        ui.add_space(8.0);
                        status_pill(ui, &pill_text, dot_col, bg_col)
                            .on_hover_text(format!("{}: {hk}", s.hotkey_prefix));
                    });
                } else {
                    let pill_reserve = 210.0;
                    let title_w = (avail_hdr - pill_reserve).max(200.0);
                    ui.horizontal_top(|ui| {
                        ui.allocate_ui_with_layout(
                            Vec2::new(title_w, 0.0),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_width(title_w);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(self.page.title(s))
                                            .strong()
                                            .size(22.0)
                                            .color(p.text),
                                    )
                                    .wrap(),
                                );
                                ui.add_space(2.0);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(self.page.subtitle(s))
                                            .size(12.5)
                                            .color(p.muted),
                                    )
                                    .wrap(),
                                );
                            },
                        );
                        ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                            status_pill(ui, &pill_text, dot_col, bg_col)
                                .on_hover_text(format!("{}: {hk}", s.hotkey_prefix));
                        });
                    });
                }
                ui.add_space(16.0);

                egui::ScrollArea::vertical().show(ui, |ui| match self.page {
                    Page::Recognition => {
                        let (_, cached_bytes) =
                            transcriber::model_cache_status(&self.cfg.model_size);
                        let dl_state = self.download.lock().unwrap().clone();
                        if dl_state.active {
                            ui.ctx().request_repaint_after(Duration::from_millis(120));
                        }

                        card(ui, p, |ui| {
                            setting_row(
                                ui,
                                p,
                                s.lbl_model,
                                i18n::model_hint(s, &self.cfg.model_size),
                                195.0,
                                |ui| {
                                    let sel = self.cfg.model_size.clone();
                                    custom_select(
                                        ui,
                                        p,
                                        "model",
                                        190.0,
                                        &mut self.cfg.model_size,
                                        &sel,
                                        MODELS.iter().map(|&m| (m.to_string(), m.to_string())),
                                    );
                                    ui.add_space(6.0);
                                    if let Some(sz) = cached_bytes {
                                        status_pill(
                                            ui,
                                            &format!("{} ({})", s.badge_cached, format_bytes(sz)),
                                            p.success,
                                            p.success_soft,
                                        );
                                    } else if dl_state.active && dl_state.model == self.cfg.model_size {
                                        let msg = match dl_state.total {
                                            Some(tot) if tot > 0 => {
                                                let pct = (dl_state.downloaded as f32 / tot as f32 * 100.0).min(100.0);
                                                format!(
                                                    "{}: {} / {} ({:.0}%)",
                                                    s.downloading_short,
                                                    format_bytes(dl_state.downloaded),
                                                    format_bytes(tot),
                                                    pct
                                                )
                                            }
                                            _ => format!(
                                                "{}: {}",
                                                s.downloading_short,
                                                format_bytes(dl_state.downloaded)
                                            ),
                                        };
                                        ui.label(RichText::new(msg).size(11.5).color(p.accent));
                                    } else {
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if !dl_state.active
                                                && styled_button(
                                                    ui,
                                                    s.btn_download_model,
                                                    Color32::WHITE,
                                                    p.accent,
                                                    Stroke::NONE,
                                                    4,
                                                    Vec2::new(96.0, 24.0),
                                                    true,
                                                )
                                                .clicked()
                                            {
                                                self.start_model_download(
                                                    self.cfg.model_size.clone(),
                                                );
                                            }
                                            status_pill(
                                                ui,
                                                s.badge_download,
                                                p.warning,
                                                p.warning_soft,
                                            );
                                        });
                                    }
                                },
                            );

                            if dl_state.active && dl_state.model == self.cfg.model_size {
                                ui.add_space(8.0);
                                let frac = dl_state
                                    .total
                                    .filter(|&t| t > 0)
                                    .map(|t| dl_state.downloaded as f32 / t as f32)
                                    .unwrap_or(0.15);
                                progress_bar(ui, p, frac, p.accent);
                            } else if let Some(err) = &dl_state.error
                                && dl_state.model == self.cfg.model_size
                            {
                                ui.add_space(6.0);
                                ui.label(RichText::new(err).size(11.5).color(p.danger));
                            }

                            row_divider(ui, p);

                            let lang_display = if self.lang_choice == "auto" {
                                s.lang_auto_option.to_string()
                            } else {
                                SPEECH_LANGS
                                    .iter()
                                    .find(|(code, _)| *code == self.lang_choice)
                                    .map(|(_, label)| (*label).to_string())
                                    .unwrap_or_else(|| self.lang_choice.clone())
                            };

                            setting_row(ui, p, s.lbl_speech_lang, s.hint_speech_lang, 215.0, |ui| {
                                custom_select(
                                    ui,
                                    p,
                                    "speech_lang",
                                    215.0,
                                    &mut self.lang_choice,
                                    &lang_display,
                                    SPEECH_LANGS.iter().map(|&(code, label)| {
                                        let disp = if code == "auto" {
                                            s.lang_auto_option.to_string()
                                        } else {
                                            label.to_string()
                                        };
                                        (code.to_string(), disp)
                                    }),
                                );
                            });

                            row_divider(ui, p);

                            setting_row(ui, p, s.lbl_device, s.hint_device, 140.0, |ui| {
                                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                    for (val, label) in [("cpu", "CPU"), ("cuda", "GPU")] {
                                        let active = self.cfg.device == val;
                                        if styled_button(
                                            ui,
                                            label,
                                            if active { Color32::WHITE } else { p.muted },
                                            if active { p.accent } else { p.bg_input },
                                            Stroke::new(1.0, if active { p.accent } else { p.border }),
                                            4,
                                            Vec2::new(66.0, 28.0),
                                            true,
                                        )
                                        .clicked()
                                        {
                                            self.cfg.device = val.to_string();
                                        }
                                    }
                                });
                            });

                            row_divider(ui, p);

                            setting_row(ui, p, s.lbl_compute, s.hint_compute, 165.0, |ui| {
                                let sel = self.cfg.compute_type.clone();
                                custom_select(
                                    ui,
                                    p,
                                    "compute",
                                    165.0,
                                    &mut self.cfg.compute_type,
                                    &sel,
                                    COMPUTES.iter().map(|&c| (c.to_string(), c.to_string())),
                                );
                            });
                        });

                        card(ui, p, |ui| {
                            setting_row(ui, p, s.lbl_beam, s.hint_beam, 192.0, |ui| {
                                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                    for b in 1..=5_u32 {
                                        let active = self.cfg.beam_size == b;
                                        if styled_button(
                                            ui,
                                            b.to_string(),
                                            if active { Color32::WHITE } else { p.muted },
                                            if active { p.accent } else { p.bg_input },
                                            Stroke::new(1.0, if active { p.accent } else { p.border }),
                                            4,
                                            Vec2::new(32.0, 28.0),
                                            true,
                                        )
                                        .clicked()
                                        {
                                            self.cfg.beam_size = b;
                                        }
                                    }
                                });
                            });

                            row_divider(ui, p);

                            setting_row(ui, p, s.lbl_vad, s.hint_vad, 48.0, |ui| {
                                toggle_switch(ui, p, &mut self.cfg.vad_filter);
                            });
                        });
                    }
                    Page::Text => {
                        card(ui, p, |ui| {
                            setting_row(ui, p, s.lbl_auto_punct, s.hint_auto_punct, 48.0, |ui| {
                                toggle_switch(ui, p, &mut self.cfg.auto_punctuation);
                            });

                            row_divider(ui, p);

                            setting_row(ui, p, s.lbl_spoken_punct, s.hint_spoken_punct, 48.0, |ui| {
                                toggle_switch(ui, p, &mut self.cfg.spoken_punctuation);
                            });

                            if self.cfg.spoken_punctuation {
                                ui.add_space(10.0);
                                egui::Frame::new()
                                    .fill(p.bg_input)
                                    .stroke(Stroke::new(1.0, p.border))
                                    .corner_radius(CornerRadius::same(5))
                                    .inner_margin(egui::Margin::symmetric(12, 8))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            RichText::new(s.spoken_punct_examples)
                                                .size(11.5)
                                                .color(p.muted),
                                        );
                                    });
                            }
                        });

                        card(ui, p, |ui| {
                            ui.label(
                                RichText::new(s.lbl_custom_dict)
                                    .strong()
                                    .size(13.5)
                                    .color(p.text),
                            );
                            ui.add_space(2.0);
                            ui.label(RichText::new(s.hint_custom_dict).size(11.5).color(p.muted));
                            ui.add_space(8.0);
                            ui.add(
                                egui::TextEdit::multiline(&mut self.cfg.custom_words)
                                    .desired_rows(3)
                                    .desired_width(f32::INFINITY)
                                    .hint_text(s.placeholder_custom_dict),
                            );
                        });
                    }
                    Page::Control => {
                        card(ui, p, |ui| {
                            let combo_text = MOD_KEYS
                                .iter()
                                .filter(|(k, _)| self.cfg.hotkey_mods.iter().any(|m| m == k))
                                .map(|(_, label)| *label)
                                .collect::<Vec<_>>()
                                .join(" + ");

                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(s.lbl_hotkey)
                                            .strong()
                                            .size(13.5)
                                            .color(p.text),
                                    );
                                    ui.label(
                                        RichText::new(s.hint_hotkey).size(11.5).color(p.muted),
                                    );
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    status_pill(
                                        ui,
                                        if combo_text.is_empty() {
                                            s.hotkey_none
                                        } else {
                                            &combo_text
                                        },
                                        p.accent,
                                        p.accent_soft,
                                    );
                                });
                            });

                            ui.add_space(12.0);
                            ui.horizontal_wrapped(|ui| {
                                for &(key, label) in MOD_KEYS {
                                    let selected = self.cfg.hotkey_mods.iter().any(|m| m == key);
                                    if styled_button(
                                        ui,
                                        label,
                                        if selected { Color32::WHITE } else { p.muted },
                                        if selected { p.accent } else { p.bg_input },
                                        Stroke::new(
                                            1.0,
                                            if selected { p.accent } else { p.border },
                                        ),
                                        4,
                                        Vec2::new(76.0, 34.0),
                                        true,
                                    )
                                    .clicked()
                                    {
                                        if selected {
                                            if self.cfg.hotkey_mods.len() > 1 {
                                                self.cfg.hotkey_mods.retain(|m| m != key);
                                            }
                                        } else {
                                            self.cfg.hotkey_mods.push(key.to_string());
                                        }
                                    }
                                    ui.add_space(8.0);
                                }
                            });
                        });

                        card(ui, p, |ui| {
                            ui.label(
                                RichText::new(s.lbl_rec_mode)
                                    .strong()
                                    .size(13.5)
                                    .color(p.text),
                            );
                            ui.add_space(8.0);
                            if selectable_card(
                                ui,
                                p,
                                self.cfg.push_to_talk,
                                s.ptt_title,
                                s.ptt_desc,
                            ) {
                                self.cfg.push_to_talk = true;
                            }
                            ui.add_space(8.0);
                            if selectable_card(
                                ui,
                                p,
                                !self.cfg.push_to_talk,
                                s.toggle_title,
                                s.toggle_desc,
                            ) {
                                self.cfg.push_to_talk = false;
                            }
                        });

                        card(ui, p, |ui| {
                            ui.label(
                                RichText::new(s.lbl_insert_mode)
                                    .strong()
                                    .size(13.5)
                                    .color(p.text),
                            );
                            ui.add_space(8.0);
                            if selectable_card(
                                ui,
                                p,
                                self.cfg.paste_mode,
                                s.paste_title,
                                s.paste_desc,
                            ) {
                                self.cfg.paste_mode = true;
                            }
                            ui.add_space(8.0);
                            if selectable_card(
                                ui,
                                p,
                                !self.cfg.paste_mode,
                                s.type_title,
                                s.type_desc,
                            ) {
                                self.cfg.paste_mode = false;
                            }

                            if self.cfg.paste_mode {
                                row_divider(ui, p);
                                setting_row(ui, p, s.lbl_restore_clip, s.hint_restore_clip, 48.0, |ui| {
                                    toggle_switch(ui, p, &mut self.cfg.restore_clipboard);
                                });
                            }
                        });
                    }
                    Page::System => {
                        card(ui, p, |ui| {
                            let mut mic_items = vec![(String::new(), s.mic_default.to_string())];
                            for m in &self.mics {
                                mic_items.push((m.clone(), m.clone()));
                            }
                            let mic_label = if self.mic_choice.is_empty() {
                                s.mic_default.to_string()
                            } else {
                                self.mic_choice.clone()
                            };
                            let prev_mic = self.mic_choice.clone();

                            setting_row(ui, p, s.lbl_mic, s.hint_mic, 252.0, |ui| {
                                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                    custom_select(
                                        ui,
                                        p,
                                        "mic",
                                        214.0,
                                        &mut self.mic_choice,
                                        &mic_label,
                                        mic_items,
                                    );
                                    if styled_button(
                                        ui,
                                        "↻",
                                        p.muted,
                                        p.bg_input,
                                        Stroke::new(1.0, p.border),
                                        4,
                                        Vec2::new(30.0, 28.0),
                                        false,
                                    )
                                    .on_hover_text(s.mic_refresh_tip)
                                    .clicked()
                                    {
                                        self.mics = audio::list_input_devices();
                                    }
                                });
                            });

                            ui.add_space(8.0);
                            let is_testing = self.mic_monitor.is_some();
                            ui.horizontal(|ui| {
                                if styled_button(
                                    ui,
                                    if is_testing {
                                        s.btn_mic_stop
                                    } else {
                                        s.btn_mic_test
                                    },
                                    if is_testing { Color32::WHITE } else { p.text },
                                    if is_testing { p.danger } else { p.bg_input },
                                    Stroke::new(1.0, if is_testing { p.danger } else { p.border }),
                                    4,
                                    Vec2::new(96.0, 28.0),
                                    is_testing,
                                )
                                .clicked()
                                {
                                    if is_testing {
                                        self.mic_monitor = None;
                                        self.mic_error = None;
                                    } else {
                                        match MicMonitor::start(&self.mic_choice) {
                                            Ok(mon) => {
                                                self.mic_monitor = Some(mon);
                                                self.mic_error = None;
                                            }
                                            Err(err) => {
                                                self.mic_error = Some(err);
                                            }
                                        }
                                    }
                                }

                                if let Some(mon) = &self.mic_monitor {
                                    ui.ctx().request_repaint_after(Duration::from_millis(40));
                                    let lvl = (mon.level() * 3.5).clamp(0.0, 1.0);
                                    let bar_col = if lvl > 0.85 {
                                        p.warning
                                    } else {
                                        p.success
                                    };
                                    ui.add_space(8.0);
                                    progress_bar(ui, p, lvl, bar_col);
                                } else if let Some(err) = &self.mic_error {
                                    ui.add_space(8.0);
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(err).size(11.5).color(p.danger),
                                        )
                                        .wrap(),
                                    );
                                } else {
                                    ui.add_space(8.0);
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(s.mic_level_hint)
                                                .size(11.5)
                                                .color(p.muted),
                                        )
                                        .wrap(),
                                    );
                                }
                            });

                            // Restart mic monitor seamlessly if user picked another microphone while testing.
                            if self.mic_choice != prev_mic && self.mic_monitor.is_some() {
                                self.mic_monitor = MicMonitor::start(&self.mic_choice).ok();
                            }

                            row_divider(ui, p);

                            setting_row(ui, p, s.lbl_autostart, s.hint_autostart, 48.0, |ui| {
                                toggle_switch(ui, p, &mut self.autostart);
                            });
                        });

                        card(ui, p, |ui| {
                            ui.label(
                                RichText::new(s.lbl_files)
                                    .strong()
                                    .size(13.5)
                                    .color(p.text),
                            );
                            ui.add_space(4.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(format!(
                                        "{}: {}\n{}: {}",
                                        s.lbl_config_path,
                                        config::config_path().display(),
                                        s.lbl_models_path,
                                        transcriber::models_dir().display()
                                    ))
                                    .size(11.5)
                                    .color(p.muted),
                                )
                                .wrap(),
                            );
                            ui.add_space(10.0);
                            ui.horizontal_wrapped(|ui| {
                                if styled_button(
                                    ui,
                                    s.btn_open_models,
                                    p.text,
                                    p.bg_input,
                                    Stroke::new(1.0, p.border),
                                    5,
                                    Vec2::new(165.0, 32.0),
                                    false,
                                )
                                .clicked()
                                {
                                    open_in_explorer(&transcriber::models_dir());
                                }

                                ui.add_space(8.0);

                                if styled_button(
                                    ui,
                                    s.btn_open_config,
                                    p.text,
                                    p.bg_input,
                                    Stroke::new(1.0, p.border),
                                    5,
                                    Vec2::new(175.0, 32.0),
                                    false,
                                )
                                .clicked()
                                {
                                    open_in_explorer(&config::config_dir());
                                }
                            });
                        });
                    }
                });
            });
    }
}

pub fn run_settings_window() {
    let cfg = config::load();
    let initial_title = i18n::strings(Lang::resolve(&cfg.ui_language)).window_title;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(initial_title)
            .with_inner_size([860.0, 660.0])
            .with_min_inner_size([780.0, 580.0]),
        ..Default::default()
    };

    let _ = eframe::run_native(
        initial_title,
        options,
        Box::new(|cc| {
            configure_fonts(&cc.egui_ctx);
            let app = SettingsApp::new();
            apply_theme(&cc.egui_ctx, app.palette());
            Ok(Box::new(app))
        }),
    );
}
