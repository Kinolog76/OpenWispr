//! Settings window using the unified reusable UI components in `crate::ui`.

use eframe::egui::{
    self, Align, Color32, CornerRadius, Key, Label, Layout, Modifiers, Pos2, Rect, RichText,
    Stroke, Vec2,
};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::audio::MicMonitor;
use crate::config::{self, Config};
use crate::i18n::{self, Lang, Strings, UI_LANGUAGE_OPTIONS};
use crate::ui::{self, ButtonVariant, Palette};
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
    #[cfg(windows)]
    ("ctrl", "Ctrl"),
    #[cfg(target_os = "macos")]
    ("ctrl", "Control"),
    #[cfg(windows)]
    ("win", "Win"),
    #[cfg(target_os = "macos")]
    ("win", "Command"),
    #[cfg(windows)]
    ("alt", "Alt"),
    #[cfg(target_os = "macos")]
    ("alt", "Option"),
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
    save_error: Option<String>,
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
        #[cfg(windows)]
        let autostart = config::autostart_enabled();
        #[cfg(target_os = "macos")]
        let autostart = false;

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
            save_error: None,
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
        if let Err(e) = config::save(&self.cfg) {
            self.saved_until = None;
            self.save_error = Some(format!("{}: {e}", config::config_path().display()));
            return;
        }
        self.save_error = None;
        #[cfg(windows)]
        config::set_autostart(self.autostart);
        self.saved_cfg = self.cfg.clone();
        self.saved_autostart = self.autostart;
        tray::signal_config_reload();
        self.saved_until = Some(Instant::now() + Duration::from_millis(2500));
    }

    fn reset_unsaved(&mut self) {
        self.save_error = None;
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
        if let Err(e) = std::thread::Builder::new()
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
        {
            let mut st = self.download.lock().unwrap();
            st.active = false;
            st.error = Some(e.to_string());
        }
    }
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

fn format_bytes(bytes: u64) -> String {
    let mb = bytes as f64 / (1024.0 * 1024.0);
    if mb >= 1000.0 {
        format!("{:.2} GB", mb / 1024.0)
    } else {
        format!("{:.0} MB", mb)
    }
}

fn reveal_folder(path: &std::path::Path) {
    #[cfg(windows)]
    let command = "explorer.exe";
    #[cfg(target_os = "macos")]
    let command = "open";
    let _ = std::process::Command::new(command).arg(path).spawn();
}

impl eframe::App for SettingsApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.last_status_poll.elapsed() >= Duration::from_millis(800) {
            self.model_ready = single_instance::is_model_ready_flag();
            #[cfg(target_os = "macos")]
            if single_instance::should_focus_settings() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            self.last_status_poll = Instant::now();
        }
        ui.ctx().request_repaint_after(Duration::from_millis(800));

        if ui.ctx().input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::S)) {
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
        ui::apply_theme(ui.ctx(), p);

        // Sidebar
        egui::Panel::left("sidebar")
            .exact_size(220.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(p.bg_sidebar)
                    .stroke(Stroke::new(1.0, p.border))
                    .inner_margin(egui::Margin::symmetric(14, 18)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui::brand_badge(ui, p);
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("OpenWispr").strong().size(16.0).color(p.text));
                        ui.label(RichText::new(s.brand_subtitle).size(11.5).color(p.muted));
                    });
                });

                ui.add_space(18.0);

                for &pg in Page::all() {
                    let resp = ui::nav_button(
                        ui,
                        p,
                        self.page == pg,
                        pg.nav_label(s),
                        |painter, center, color| draw_nav_icon(painter, center, pg, color),
                    );
                    if resp.clicked() && self.page != pg {
                        self.mic_monitor = None;
                        self.page = pg;
                    }
                    ui.add_space(4.0);
                }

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

                    let sidebar_w = ui.available_width();
                    ui::select(
                        ui,
                        p,
                        "ui_language_sidebar",
                        sidebar_w,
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
                    if ui::button(
                        ui,
                        p,
                        ButtonVariant::Secondary,
                        theme_label,
                        Vec2::new(sidebar_w, 32.0),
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
                    if let Some(error) = &self.save_error {
                        ui.add(Label::new(RichText::new(error).color(p.danger)).truncate())
                            .on_hover_text(error);
                    } else if let Some(until) = self.saved_until {
                        if Instant::now() < until {
                            ui::pill(ui, s.status_saved, p.success, p.success_soft);
                            ui.ctx().request_repaint_after(Duration::from_millis(200));
                        } else {
                            self.saved_until = None;
                        }
                    } else if dirty {
                        ui::pill(ui, s.status_unsaved, p.warning, p.warning_soft);
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui::button(
                            ui,
                            p,
                            ButtonVariant::Secondary,
                            s.btn_close,
                            Vec2::new(96.0, 34.0),
                        )
                        .clicked()
                        {
                            self.mic_monitor = None;
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }

                        ui.add_space(8.0);

                        if ui::button(
                            ui,
                            p,
                            ButtonVariant::Primary,
                            s.btn_save,
                            Vec2::new(112.0, 34.0),
                        )
                        .on_hover_text(if cfg!(target_os = "macos") { "⌘S" } else { "Ctrl+S" })
                        .clicked()
                        {
                            self.save();
                        }

                        if dirty {
                            ui.add_space(8.0);
                            if ui::button(
                                ui,
                                p,
                                ButtonVariant::Ghost,
                                s.btn_reset,
                                Vec2::new(84.0, 34.0),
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
            .frame(
                egui::Frame::new()
                    .fill(p.bg_app)
                    .inner_margin(egui::Margin::symmetric(24, 20)),
            )
            .show(ui, |ui| {
                // Header row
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
                            Label::new(
                                RichText::new(self.page.title(s))
                                    .strong()
                                    .size(22.0)
                                    .color(p.text),
                            )
                            .wrap(),
                        );
                        ui.add_space(2.0);
                        ui.add(
                            Label::new(
                                RichText::new(self.page.subtitle(s)).size(12.5).color(p.muted),
                            )
                            .wrap(),
                        );
                        ui.add_space(8.0);
                        ui::pill(ui, &pill_text, dot_col, bg_col)
                            .on_hover_text(format!("{}: {hk}", s.hotkey_prefix));
                    });
                } else {
                    let pill_reserve = 220.0;
                    let title_w = (avail_hdr - pill_reserve).max(200.0);
                    ui.scope(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.horizontal(|ui| {
                            ui.allocate_ui_with_layout(
                                Vec2::new(title_w, 0.0),
                                Layout::top_down(Align::Min),
                                |ui| {
                                    ui.set_width(title_w);
                                    ui.add(
                                        Label::new(
                                            RichText::new(self.page.title(s))
                                                .strong()
                                                .size(22.0)
                                                .color(p.text),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(2.0);
                                    ui.add(
                                        Label::new(
                                            RichText::new(self.page.subtitle(s))
                                                .size(12.5)
                                                .color(p.muted),
                                        )
                                        .wrap(),
                                    );
                                },
                            );
                            ui.allocate_ui_with_layout(
                                Vec2::new(avail_hdr - title_w, 0.0),
                                Layout::right_to_left(Align::TOP),
                                |ui| {
                                    ui::pill(ui, &pill_text, dot_col, bg_col)
                                        .on_hover_text(format!("{}: {hk}", s.hotkey_prefix));
                                },
                            );
                        });
                    });
                }
                ui.add_space(16.0);

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // Reserve right clearance so scrollbar never crowds cards.
                        let content_w = (ui.available_width() - 8.0).max(320.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(content_w, 0.0),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_width(content_w);
                                self.render_page(ui, p, s);
                            },
                        );
                    });
            });
    }
}

impl SettingsApp {
    fn render_page(&mut self, ui: &mut egui::Ui, p: Palette, s: &Strings) {
        match self.page {
            Page::Recognition => {
                let (_, cached_bytes) = transcriber::model_cache_status(&self.cfg.model_size);
                let dl_state = self.download.lock().unwrap().clone();
                if dl_state.active {
                    ui.ctx().request_repaint_after(Duration::from_millis(120));
                }

                ui::card(ui, p, |ui| {
                    ui::section_row(
                        ui,
                        p,
                        s.lbl_model,
                        i18n::model_hint(s, &self.cfg.model_size),
                        ui::SELECT_WIDTH,
                        |ui| {
                            let sel = self.cfg.model_size.clone();
                            ui::select(
                                ui,
                                p,
                                "model",
                                ui::SELECT_WIDTH,
                                &mut self.cfg.model_size,
                                &sel,
                                MODELS.iter().map(|&m| (m.to_string(), m.to_string())),
                            );
                        },
                    );

                    ui.add_space(8.0);
                    if let Some(sz) = cached_bytes {
                        ui::pill(
                            ui,
                            &format!("{} ({})", s.badge_cached, format_bytes(sz)),
                            p.success,
                            p.success_soft,
                        );
                    } else if dl_state.active && dl_state.model == self.cfg.model_size {
                        let msg = match dl_state.total {
                            Some(tot) if tot > 0 => {
                                let pct =
                                    (dl_state.downloaded as f32 / tot as f32 * 100.0).min(100.0);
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
                        ui.add_space(6.0);
                        let frac = dl_state
                            .total
                            .filter(|&t| t > 0)
                            .map(|t| dl_state.downloaded as f32 / t as f32)
                            .unwrap_or(0.15);
                        ui::progress_bar(ui, p, frac, p.accent);
                    } else {
                        ui.horizontal_wrapped(|ui| {
                            ui::pill(ui, s.badge_download, p.warning, p.warning_soft);
                            if !dl_state.active
                                && ui::button(
                                    ui,
                                    p,
                                    ButtonVariant::Primary,
                                    s.btn_download_model,
                                    Vec2::new(112.0, 26.0),
                                )
                                .clicked()
                            {
                                self.start_model_download(self.cfg.model_size.clone());
                            }
                        });
                        if let Some(err) = &dl_state.error
                            && dl_state.model == self.cfg.model_size
                        {
                            ui.add_space(4.0);
                            ui.add(
                                Label::new(RichText::new(err).size(11.5).color(p.danger)).wrap(),
                            );
                        }
                    }

                    ui::divider(ui, p);

                    let lang_display = if self.lang_choice == "auto" {
                        s.lang_auto_option.to_string()
                    } else {
                        SPEECH_LANGS
                            .iter()
                            .find(|(code, _)| *code == self.lang_choice)
                            .map(|(_, label)| (*label).to_string())
                            .unwrap_or_else(|| self.lang_choice.clone())
                    };

                    ui::section_row(
                        ui,
                        p,
                        s.lbl_speech_lang,
                        s.hint_speech_lang,
                        ui::SELECT_WIDTH,
                        |ui| {
                            ui::select(
                                ui,
                                p,
                                "speech_lang",
                                ui::SELECT_WIDTH,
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
                        },
                    );

                    ui::divider(ui, p);

                    #[cfg(windows)]
                    ui::section_row(ui, p, s.lbl_device, s.hint_device, 136.0, |ui| {
                        let items = [("cpu".to_string(), "CPU"), ("cuda".to_string(), "GPU")];
                        ui::segmented(ui, p, &mut self.cfg.device, &items, 66.0);
                    });

                });

                ui::card(ui, p, |ui| {
                    ui::section_row(ui, p, s.lbl_beam, s.hint_beam, 176.0, |ui| {
                        let items = [(1, "1"), (2, "2"), (3, "3"), (4, "4"), (5, "5")];
                        ui::segmented(ui, p, &mut self.cfg.beam_size, &items, 32.0);
                    });

                    ui::divider(ui, p);

                    ui::section_row(ui, p, s.lbl_vad, s.hint_vad, ui::TOGGLE_WIDTH, |ui| {
                        ui::toggle(ui, p, &mut self.cfg.vad_filter);
                    });
                });
            }
            Page::Text => {
                ui::card(ui, p, |ui| {
                    ui::section_row(
                        ui,
                        p,
                        s.lbl_auto_punct,
                        s.hint_auto_punct,
                        ui::TOGGLE_WIDTH,
                        |ui| {
                            ui::toggle(ui, p, &mut self.cfg.auto_punctuation);
                        },
                    );

                    ui::divider(ui, p);

                    ui::section_row(
                        ui,
                        p,
                        s.lbl_spoken_punct,
                        s.hint_spoken_punct,
                        ui::TOGGLE_WIDTH,
                        |ui| {
                            ui::toggle(ui, p, &mut self.cfg.spoken_punctuation);
                        },
                    );

                    if self.cfg.spoken_punctuation {
                        ui.add_space(10.0);
                        egui::Frame::new()
                            .fill(p.bg_input)
                            .stroke(Stroke::new(1.0, p.border))
                            .corner_radius(CornerRadius::same(ui::RADIUS_CONTROL))
                            .inner_margin(egui::Margin::symmetric(12, 8))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.add(
                                    Label::new(
                                        RichText::new(s.spoken_punct_examples)
                                            .size(11.5)
                                            .color(p.muted),
                                    )
                                    .wrap(),
                                );
                            });
                    }
                });

                ui::card(ui, p, |ui| {
                    ui.label(RichText::new(s.lbl_custom_dict).strong().size(13.5).color(p.text));
                    ui.add_space(2.0);
                    ui.add(Label::new(RichText::new(s.hint_custom_dict).size(11.5).color(p.muted)).wrap());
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
                ui::card(ui, p, |ui| {
                    let combo_text = MOD_KEYS
                        .iter()
                        .filter(|(k, _)| self.cfg.hotkey_mods.iter().any(|m| m == k))
                        .map(|(_, label)| *label)
                        .collect::<Vec<_>>()
                        .join(" + ");

                    ui::section_row(ui, p, s.lbl_hotkey, s.hint_hotkey, 140.0, |ui| {
                        ui::pill(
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

                    ui.add_space(12.0);
                    ui.horizontal_wrapped(|ui| {
                        for &(key, label) in MOD_KEYS {
                            let selected = self.cfg.hotkey_mods.iter().any(|m| m == key);
                            if ui::chip_toggle(ui, p, label, selected, Vec2::new(76.0, 34.0))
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
                        }
                    });
                });

                ui::card(ui, p, |ui| {
                    ui.label(RichText::new(s.lbl_rec_mode).strong().size(13.5).color(p.text));
                    ui.add_space(8.0);
                    if ui::option_card(ui, p, self.cfg.push_to_talk, s.ptt_title, s.ptt_desc) {
                        self.cfg.push_to_talk = true;
                    }
                    ui.add_space(8.0);
                    if ui::option_card(ui, p, !self.cfg.push_to_talk, s.toggle_title, s.toggle_desc)
                    {
                        self.cfg.push_to_talk = false;
                    }
                });

                ui::card(ui, p, |ui| {
                    ui.label(RichText::new(s.lbl_insert_mode).strong().size(13.5).color(p.text));
                    ui.add_space(8.0);
                    #[cfg(windows)]
                    let (paste_title, type_title) = (s.paste_title, s.type_title);
                    #[cfg(target_os = "macos")]
                    let (paste_title, type_title) = (
                        &*s.paste_title.replace("Ctrl+V", "⌘V").replace("Strg+V", "⌘V"),
                        s.type_title.trim_end_matches(" (SendInput Unicode)"),
                    );
                    if ui::option_card(ui, p, self.cfg.paste_mode, paste_title, s.paste_desc) {
                        self.cfg.paste_mode = true;
                    }
                    ui.add_space(8.0);
                    if ui::option_card(ui, p, !self.cfg.paste_mode, type_title, s.type_desc) {
                        self.cfg.paste_mode = false;
                    }

                    if self.cfg.paste_mode {
                        ui::divider(ui, p);
                        ui::section_row(
                            ui,
                            p,
                            s.lbl_restore_clip,
                            s.hint_restore_clip,
                            ui::TOGGLE_WIDTH,
                            |ui| {
                                ui::toggle(ui, p, &mut self.cfg.restore_clipboard);
                            },
                        );
                    }
                });
            }
            Page::System => {
                ui::card(ui, p, |ui| {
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
                    #[cfg(windows)]
                    let mic_hint = s.hint_mic;
                    #[cfg(target_os = "macos")]
                    let mic_hint = &s.hint_mic.replace("Windows", "macOS");

                    ui::section_row(
                        ui,
                        p,
                        s.lbl_mic,
                        mic_hint,
                        ui::SELECT_WIDTH + 38.0,
                        |ui| {
                            ui.scope(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                    ui::select(
                                        ui,
                                        p,
                                        "mic",
                                        ui::SELECT_WIDTH,
                                        &mut self.mic_choice,
                                        &mic_label,
                                        mic_items,
                                    );
                                    if ui::button(
                                        ui,
                                        p,
                                        ButtonVariant::Secondary,
                                        "↻",
                                        Vec2::new(32.0, 32.0),
                                    )
                                    .on_hover_text(s.mic_refresh_tip)
                                    .clicked()
                                    {
                                        self.mics = audio::list_input_devices();
                                    }
                                });
                            });
                        },
                    );

                    ui.add_space(10.0);
                    let is_testing = self.mic_monitor.is_some();
                    ui.horizontal(|ui| {
                        let btn_variant = if is_testing {
                            ButtonVariant::Danger
                        } else {
                            ButtonVariant::Secondary
                        };
                        let btn_label = if is_testing {
                            s.btn_mic_stop
                        } else {
                            s.btn_mic_test
                        };
                        if ui::button(ui, p, btn_variant, btn_label, Vec2::new(96.0, 28.0))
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

                        ui.add_space(8.0);
                        if let Some(mon) = &self.mic_monitor {
                            ui.ctx().request_repaint_after(Duration::from_millis(40));
                            let lvl = (mon.level() * 3.5).clamp(0.0, 1.0);
                            let bar_col = if lvl > 0.85 { p.warning } else { p.success };
                            ui::progress_bar(ui, p, lvl, bar_col);
                        } else if let Some(err) = &self.mic_error {
                            ui.add(Label::new(RichText::new(err).size(11.5).color(p.danger)).wrap());
                        } else {
                            ui.add(
                                Label::new(RichText::new(s.mic_level_hint).size(11.5).color(p.muted))
                                    .wrap(),
                            );
                        }
                    });

                    if self.mic_choice != prev_mic && self.mic_monitor.is_some() {
                        self.mic_monitor = MicMonitor::start(&self.mic_choice).ok();
                    }

                    #[cfg(windows)]
                    {
                        ui::divider(ui, p);

                        ui::section_row(
                            ui,
                            p,
                            s.lbl_autostart,
                            s.hint_autostart,
                            ui::TOGGLE_WIDTH,
                            |ui| {
                                ui::toggle(ui, p, &mut self.autostart);
                            },
                        );
                    }

                    #[cfg(target_os = "macos")]
                    {
                        ui::divider(ui, p);
                        let (label, hint) = crate::input::permissions_labels(self.resolved_lang());
                        if ui.button(label).clicked() {
                            crate::input::request_permissions();
                        }
                        ui.label(hint);
                    }
                });

                ui::card(ui, p, |ui| {
                    ui.label(RichText::new(s.lbl_files).strong().size(13.5).color(p.text));
                    ui.add_space(4.0);
                    ui.add(
                        Label::new(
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
                        if ui::button(
                            ui,
                            p,
                            ButtonVariant::Secondary,
                            s.btn_open_models,
                            Vec2::new(165.0, 32.0),
                        )
                        .clicked()
                        {
                            reveal_folder(&transcriber::models_dir());
                        }

                        if ui::button(
                            ui,
                            p,
                            ButtonVariant::Secondary,
                            s.btn_open_config,
                            Vec2::new(175.0, 32.0),
                        )
                        .clicked()
                        {
                            reveal_folder(&config::config_dir());
                        }
                    });
                });
            }
        }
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
            ui::configure_fonts(&cc.egui_ctx);
            let app = SettingsApp::new();
            ui::apply_theme(&cc.egui_ctx, app.palette());
            Ok(Box::new(app))
        }),
    );
}
