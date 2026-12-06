//! Native DPI-aware settings window built with `eframe` (`egui`).

use eframe::egui;
use std::time::{Duration, Instant};

use crate::audio;
use crate::config::{self, Config};
use crate::tray;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const MODELS: &[&str] = &[
    "tiny",
    "base",
    "small",
    "medium",
    "large-v3",
    "large-v3-turbo",
];

fn model_hint(model: &str) -> &'static str {
    match model {
        "tiny" => "~75 МБ · очень быстро, черновое качество",
        "base" => "~140 МБ · быстро, простые фразы",
        "small" => "~460 МБ · баланс скорости и качества",
        "medium" => "~1.5 ГБ · точно, медленнее на CPU",
        "large-v3" => "~3 ГБ · максимум качества, медленно на CPU",
        "large-v3-turbo" => "~1.6 ГБ · качество large, быстрее medium",
        _ => "",
    }
}

const DEVICES: &[&str] = &["cpu", "cuda"];
const COMPUTES: &[&str] = &["int8", "float16", "int8_float16"];
const LANGS: &[&str] = &["auto", "ru", "en", "uk", "de", "fr", "es", "it", "pl"];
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
        &[
            Page::Recognition,
            Page::Text,
            Page::Control,
            Page::System,
        ]
    }

    fn title(self) -> &'static str {
        match self {
            Page::Recognition => "Распознавание",
            Page::Text => "Текст",
            Page::Control => "Управление",
            Page::System => "Система",
        }
    }

    fn subtitle(self) -> &'static str {
        match self {
            Page::Recognition => "Настройки модели и параметров распознавания речи",
            Page::Text => "Настройки обработки и форматирования текста",
            Page::Control => "Настройки горячих клавиш и поведения записи",
            Page::System => "Системные настройки приложения",
        }
    }
}

const BG: egui::Color32 = egui::Color32::WHITE;
const BORDER: egui::Color32 = egui::Color32::from_rgb(0xE5, 0xE7, 0xEB);
const TEXT_COLOR: egui::Color32 = egui::Color32::from_rgb(0x11, 0x18, 0x27);
const MUTED: egui::Color32 = egui::Color32::from_rgb(0x6B, 0x72, 0x80);
const FAINT: egui::Color32 = egui::Color32::from_rgb(0x9C, 0xA3, 0xAF);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(0x5B, 0x4E, 0xE9);
const ACCENT_SOFT: egui::Color32 = egui::Color32::from_rgb(0xEE, 0xEB, 0xFC);
const TRACK_OFF: egui::Color32 = egui::Color32::from_rgb(0xD1, 0xD5, 0xDB);

struct SettingsApp {
    page: Page,
    cfg: Config,
    lang_choice: String,
    mic_choice: String,
    mics: Vec<String>,
    autostart: bool,
    saved_until: Option<Instant>,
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
            "По умолчанию".to_string()
        };

        Self {
            page: Page::Recognition,
            cfg,
            lang_choice,
            mic_choice,
            mics,
            autostart: config::autostart_enabled(),
            saved_until: None,
        }
    }

    fn save(&mut self) {
        self.cfg.language = if self.lang_choice == "auto" {
            String::new()
        } else {
            self.lang_choice.clone()
        };
        self.cfg.input_device = if self.mic_choice == "По умолчанию" {
            String::new()
        } else {
            self.mic_choice.clone()
        };
        if self.cfg.hotkey_mods.is_empty() {
            self.cfg.hotkey_mods = vec!["ctrl".to_string(), "win".to_string()];
        }
        let _ = config::save(&self.cfg);
        config::set_autostart(self.autostart);
        tray::signal_config_reload();
        self.saved_until = Some(Instant::now() + Duration::from_millis(2500));
    }
}

fn configure_fonts_and_style(ctx: &egui::Context) {
    // Load Windows Segoe UI so Cyrillic glyphs always render crisply.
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

    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = BG;
    visuals.window_fill = BG;
    visuals.override_text_color = Some(TEXT_COLOR);
    visuals.selection.bg_fill = ACCENT;
    visuals.selection.stroke = egui::Stroke::new(1.0, ACCENT);
    ctx.set_visuals(visuals);
}

fn toggle_switch(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let desired_size = egui::vec2(44.0, 24.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let how_on = ui.ctx().animate_bool_responsive(response.id, *on);
        let fill = if *on { ACCENT } else { TRACK_OFF };
        let radius = rect.height() * 0.5;
        ui.painter().rect_filled(rect, radius, fill);
        let circle_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
        ui.painter().circle_filled(
            egui::pos2(circle_x, rect.center().y),
            radius - 3.0,
            egui::Color32::WHITE,
        );
    }
    response
}

fn card(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(BG)
        .stroke(egui::Stroke::new(1.0, BORDER))
        .corner_radius(6.0)
        .inner_margin(egui::Margin::symmetric(16, 14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
    ui.add_space(10.0);
}

fn setting_row(
    ui: &mut egui::Ui,
    title: &str,
    hint: &str,
    add_control: impl FnOnce(&mut egui::Ui),
) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_max_width(300.0);
            ui.label(egui::RichText::new(title).strong().size(13.5).color(TEXT_COLOR));
            if !hint.is_empty() {
                ui.label(egui::RichText::new(hint).size(11.5).color(MUTED));
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            add_control(ui);
        });
    });
    ui.add_space(8.0);
}

impl eframe::App for SettingsApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Header
        egui::Panel::top("header")
            .frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::symmetric(18, 12)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("OpenWispr").strong().size(18.0).color(TEXT_COLOR));
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("локальный голосовой ввод")
                            .size(12.5)
                            .color(MUTED),
                    );
                });
            });

        // Sidebar
        egui::Panel::left("sidebar")
            .exact_size(190.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .stroke(egui::Stroke::new(1.0, BORDER))
                    .inner_margin(egui::Margin::symmetric(10, 14)),
            )
            .show(ui, |ui| {
                for &p in Page::all() {
                    let active = self.page == p;
                    let fill = if active { ACCENT_SOFT } else { BG };
                    let text_col = if active { ACCENT } else { MUTED };
                    let btn = egui::Button::new(
                        egui::RichText::new(p.title()).strong().size(13.5).color(text_col),
                    )
                    .fill(fill)
                    .frame(false)
                    .min_size(egui::vec2(ui.available_width(), 34.0));
                    if ui.add(btn).clicked() {
                        self.page = p;
                    }
                    ui.add_space(4.0);
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.label(egui::RichText::new(format!("v{VERSION} · Rust")).size(11.0).color(FAINT));
                    ui.label(egui::RichText::new("OpenWispr").strong().size(12.5).color(TEXT_COLOR));
                });
            });

        // Bottom action bar
        egui::Panel::bottom("footer")
            .frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::symmetric(22, 12)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(until) = self.saved_until {
                        if Instant::now() < until {
                            ui.label(egui::RichText::new("Сохранено ✓").size(13.0).color(ACCENT));
                            ui.ctx().request_repaint_after(Duration::from_millis(200));
                        } else {
                            self.saved_until = None;
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let close_btn = egui::Button::new(
                            egui::RichText::new("Закрыть").size(13.0).color(MUTED),
                        )
                        .fill(BG)
                        .stroke(egui::Stroke::new(1.0, BORDER))
                        .min_size(egui::vec2(96.0, 32.0));
                        if ui.add(close_btn).clicked() {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }

                        ui.add_space(8.0);

                        let save_btn = egui::Button::new(
                            egui::RichText::new("Сохранить").strong().size(13.0).color(egui::Color32::WHITE),
                        )
                        .fill(ACCENT)
                        .min_size(egui::vec2(106.0, 32.0));
                        if ui.add(save_btn).clicked() {
                            self.save();
                        }
                    });
                });
            });

        // Main content area
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::symmetric(22, 16)))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(self.page.title())
                        .strong()
                        .size(21.0)
                        .color(TEXT_COLOR),
                );
                ui.label(
                    egui::RichText::new(self.page.subtitle())
                        .size(12.5)
                        .color(MUTED),
                );
                ui.add_space(14.0);

                egui::ScrollArea::vertical().show(ui, |ui| match self.page {
                    Page::Recognition => {
                        card(ui, |ui| {
                            let hint = model_hint(&self.cfg.model_size);
                            setting_row(ui, "Модель", hint, |ui| {
                                egui::ComboBox::from_id_salt("model")
                                    .width(160.0)
                                    .selected_text(&self.cfg.model_size)
                                    .show_ui(ui, |ui| {
                                        for &m in MODELS {
                                            ui.selectable_value(
                                                &mut self.cfg.model_size,
                                                m.to_string(),
                                                m,
                                            );
                                        }
                                    });
                            });

                            setting_row(
                                ui,
                                "Язык",
                                "Код языка (ru, en…) быстрее и точнее. auto — определять по речи.",
                                |ui| {
                                    egui::ComboBox::from_id_salt("lang")
                                        .width(160.0)
                                        .selected_text(&self.lang_choice)
                                        .show_ui(ui, |ui| {
                                            for &l in LANGS {
                                                ui.selectable_value(
                                                    &mut self.lang_choice,
                                                    l.to_string(),
                                                    l,
                                                );
                                            }
                                        });
                                },
                            );

                            setting_row(
                                ui,
                                "Устройство",
                                "cuda/gpu — при сборке с Vulkan/CUDA. Иначе cpu.",
                                |ui| {
                                    egui::ComboBox::from_id_salt("device")
                                        .width(160.0)
                                        .selected_text(&self.cfg.device)
                                        .show_ui(ui, |ui| {
                                            for &d in DEVICES {
                                                ui.selectable_value(
                                                    &mut self.cfg.device,
                                                    d.to_string(),
                                                    d,
                                                );
                                            }
                                        });
                                },
                            );

                            setting_row(
                                ui,
                                "Вычисления",
                                "int8 для CPU, float16 для GPU.",
                                |ui| {
                                    egui::ComboBox::from_id_salt("compute")
                                        .width(160.0)
                                        .selected_text(&self.cfg.compute_type)
                                        .show_ui(ui, |ui| {
                                            for &c in COMPUTES {
                                                ui.selectable_value(
                                                    &mut self.cfg.compute_type,
                                                    c.to_string(),
                                                    c,
                                                );
                                            }
                                        });
                                },
                            );

                            setting_row(
                                ui,
                                "Точность (beam)",
                                "1 — максимально быстро, 5 — максимально точно.",
                                |ui| {
                                    ui.add(egui::Slider::new(&mut self.cfg.beam_size, 1..=5));
                                },
                            );

                            setting_row(
                                ui,
                                "Фильтр тишины (VAD)",
                                "Обрезает паузы — меньше «галлюцинаций» на тишине.",
                                |ui| {
                                    toggle_switch(ui, &mut self.cfg.vad_filter);
                                },
                            );
                        });
                    }
                    Page::Text => {
                        card(ui, |ui| {
                            setting_row(
                                ui,
                                "Автопунктуация",
                                "Модель сама ставит запятые, точки и заглавные буквы.",
                                |ui| {
                                    toggle_switch(ui, &mut self.cfg.auto_punctuation);
                                },
                            );
                        });
                        card(ui, |ui| {
                            setting_row(
                                ui,
                                "Голосовые команды пунктуации",
                                "Скажите «запятая», «точка», «новая строка» — вставится знак.",
                                |ui| {
                                    toggle_switch(ui, &mut self.cfg.spoken_punctuation);
                                },
                            );
                        });
                        card(ui, |ui| {
                            ui.label(
                                egui::RichText::new("Свой словарь")
                                    .strong()
                                    .size(13.5)
                                    .color(TEXT_COLOR),
                            );
                            ui.add_space(6.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut self.cfg.custom_words)
                                    .desired_width(f32::INFINITY)
                                    .hint_text("Введите слова или термины через запятую"),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new(
                                    "Термины через запятую — модель будет их узнавать.\nНапример: Kubernetes, OpenWispr, деплой, пул-реквест",
                                )
                                .size(11.5)
                                .color(MUTED),
                            );
                        });
                    }
                    Page::Control => {
                        card(ui, |ui| {
                            let combo_text = MOD_KEYS
                                .iter()
                                .filter(|(k, _)| self.cfg.hotkey_mods.iter().any(|m| m == k))
                                .map(|(_, label)| *label)
                                .collect::<Vec<_>>()
                                .join(" + ");

                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("Горячая клавиша")
                                        .strong()
                                        .size(13.5)
                                        .color(TEXT_COLOR),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(if combo_text.is_empty() {
                                                "Выберите клавишу"
                                            } else {
                                                &combo_text
                                            })
                                            .strong()
                                            .color(ACCENT),
                                        );
                                    },
                                );
                            });
                            ui.label(
                                egui::RichText::new("Держите комбинацию и говорите.")
                                    .size(11.5)
                                    .color(MUTED),
                            );
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                for &(key, label) in MOD_KEYS {
                                    let selected = self.cfg.hotkey_mods.iter().any(|m| m == key);
                                    let fill = if selected { ACCENT } else { BG };
                                    let fg = if selected { egui::Color32::WHITE } else { MUTED };
                                    let chip = egui::Button::new(
                                        egui::RichText::new(label).strong().color(fg),
                                    )
                                    .fill(fill)
                                    .stroke(egui::Stroke::new(1.0, if selected { ACCENT } else { BORDER }))
                                    .min_size(egui::vec2(64.0, 30.0));
                                    if ui.add(chip).clicked() {
                                        if selected {
                                            if self.cfg.hotkey_mods.len() > 1 {
                                                self.cfg.hotkey_mods.retain(|m| m != key);
                                            }
                                        } else {
                                            self.cfg.hotkey_mods.push(key.to_string());
                                        }
                                    }
                                    ui.add_space(6.0);
                                }
                            });
                        });

                        card(ui, |ui| {
                            ui.label(
                                egui::RichText::new("Режим записи")
                                    .strong()
                                    .size(13.5)
                                    .color(TEXT_COLOR),
                            );
                            ui.add_space(6.0);
                            ui.radio_value(
                                &mut self.cfg.push_to_talk,
                                true,
                                "Зажать и держать (push-to-talk)",
                            );
                            ui.radio_value(
                                &mut self.cfg.push_to_talk,
                                false,
                                "Нажать — начать, нажать — остановить",
                            );
                        });

                        card(ui, |ui| {
                            ui.label(
                                egui::RichText::new("Вставка текста")
                                    .strong()
                                    .size(13.5)
                                    .color(TEXT_COLOR),
                            );
                            ui.add_space(6.0);
                            ui.checkbox(
                                &mut self.cfg.paste_mode,
                                "Через буфер обмена (Ctrl+V)",
                            );
                            ui.label(
                                egui::RichText::new(
                                    "Надёжно для кириллицы. Иначе печатает посимвольно.",
                                )
                                .size(11.5)
                                .color(MUTED),
                            );
                            ui.add_space(4.0);
                            ui.checkbox(
                                &mut self.cfg.restore_clipboard,
                                "Восстанавливать буфер после вставки",
                            );
                        });
                    }
                    Page::System => {
                        card(ui, |ui| {
                            let mut mic_list = vec!["По умолчанию".to_string()];
                            mic_list.extend(self.mics.iter().cloned());

                            setting_row(
                                ui,
                                "Микрофон",
                                "«По умолчанию» — системный микрофон Windows.",
                                |ui| {
                                    egui::ComboBox::from_id_salt("mic")
                                        .width(240.0)
                                        .selected_text(&self.mic_choice)
                                        .show_ui(ui, |ui| {
                                            for m in &mic_list {
                                                ui.selectable_value(
                                                    &mut self.mic_choice,
                                                    m.clone(),
                                                    m,
                                                );
                                            }
                                        });
                                },
                            );

                            setting_row(
                                ui,
                                "Запуск с системой",
                                "Тихий старт в трее при входе в систему.",
                                |ui| {
                                    toggle_switch(ui, &mut self.autostart);
                                },
                            );
                        });
                    }
                });
            });
    }
}

pub fn run_settings_window() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("OpenWispr — настройки")
            .with_inner_size([780.0, 620.0])
            .with_resizable(false),
        ..Default::default()
    };

    let _ = eframe::run_native(
        "OpenWispr — настройки",
        options,
        Box::new(|cc| {
            configure_fonts_and_style(&cc.egui_ctx);
            Ok(Box::new(SettingsApp::new()))
        }),
    );
}
