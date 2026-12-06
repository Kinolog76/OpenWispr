//! Unified reusable UI design system for OpenWispr (`egui`).

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Label, Layout, Pos2, Rect,
    Response, RichText, Sense, Stroke, Ui, Vec2, style::StyleModifier,
};

pub const RADIUS_CARD: u8 = 6;
pub const RADIUS_CONTROL: u8 = 5;
pub const RADIUS_SMALL: u8 = 4;

pub const SELECT_WIDTH: f32 = 216.0;
pub const TOGGLE_WIDTH: f32 = 44.0;
pub const ROW_GAP: f32 = 16.0;

#[derive(Clone, Copy)]
pub struct Palette {
    pub is_dark: bool,
    pub bg_app: Color32,
    pub bg_sidebar: Color32,
    pub bg_card: Color32,
    pub bg_input: Color32,
    pub bg_hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub track_off: Color32,
    pub success: Color32,
    pub success_soft: Color32,
    pub warning: Color32,
    pub warning_soft: Color32,
    pub danger: Color32,
}

impl Palette {
    pub fn dark() -> Self {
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
            accent_soft: Color32::from_rgb(0x25, 0x27, 0x46),
            track_off: Color32::from_rgb(0x33, 0x41, 0x55),
            success: Color32::from_rgb(0x10, 0xB9, 0x81),
            success_soft: Color32::from_rgb(0x11, 0x2C, 0x25),
            warning: Color32::from_rgb(0xF5, 0x9E, 0x0B),
            warning_soft: Color32::from_rgb(0x2D, 0x23, 0x12),
            danger: Color32::from_rgb(0xEF, 0x44, 0x44),
        }
    }

    pub fn light() -> Self {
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

#[derive(Clone, Copy)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Danger,
    Ghost,
}

pub fn configure_fonts(ctx: &egui::Context) {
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

pub fn apply_theme(ctx: &egui::Context, p: Palette) {
    let mut visuals = if p.is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    visuals.panel_fill = p.bg_app;
    visuals.window_fill = p.bg_card;
    visuals.window_stroke = Stroke::new(1.0, p.border);
    visuals.window_corner_radius = CornerRadius::same(RADIUS_CARD);
    visuals.menu_corner_radius = CornerRadius::same(RADIUS_CONTROL);
    visuals.extreme_bg_color = p.bg_input;
    visuals.faint_bg_color = p.bg_hover;
    visuals.override_text_color = Some(p.text);
    visuals.selection.bg_fill = p.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0, p.accent);

    let r = CornerRadius::same(RADIUS_CONTROL);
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

pub fn brand_badge(ui: &mut Ui, p: Palette) {
    let size = Vec2::splat(34.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(RADIUS_CONTROL), p.accent);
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

pub fn nav_button(
    ui: &mut Ui,
    p: Palette,
    active: bool,
    label: &str,
    paint_icon: impl FnOnce(&egui::Painter, Pos2, Color32),
) -> Response {
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.0), Sense::click());
    if ui.is_rect_visible(rect) {
        if active {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(RADIUS_CONTROL), p.accent_soft);
        } else if resp.hovered() {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(RADIUS_CONTROL), p.bg_hover);
        }

        let icon_color = if active { p.accent } else { p.muted };
        paint_icon(
            ui.painter(),
            Pos2::new(rect.left() + 18.0, rect.center().y),
            icon_color,
        );

        ui.painter().text(
            Pos2::new(rect.left() + 36.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(13.5),
            if active { p.text } else { p.muted },
        );
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn card(ui: &mut Ui, p: Palette, add_contents: impl FnOnce(&mut Ui)) {
    let outer_w = ui.available_width();
    egui::Frame::new()
        .fill(p.bg_card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(RADIUS_CARD))
        .inner_margin(egui::Margin::symmetric(18, 16))
        .show(ui, |ui| {
            let inner_w = (outer_w - 36.0).max(200.0);
            ui.set_min_width(inner_w);
            ui.set_max_width(inner_w);
            add_contents(ui);
        });
    ui.add_space(12.0);
}

pub fn divider(ui: &mut Ui, p: Palette) {
    ui.add_space(10.0);
    let rect = ui.available_rect_before_wrap();
    let y = rect.top();
    ui.painter().line_segment(
        [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
        Stroke::new(1.0, p.border),
    );
    ui.add_space(10.0);
}

/// Responsive two-column setting row: exact width accounting prevents right-edge clipping,
/// and narrow viewports cleanly stack the control under the wrapped description.
pub fn section_row(
    ui: &mut Ui,
    p: Palette,
    title: &str,
    hint: &str,
    control_w: f32,
    add_control: impl FnOnce(&mut Ui),
) {
    let total_w = ui.available_width();
    let min_text_w = 190.0;

    if total_w < control_w + min_text_w + ROW_GAP {
        ui.vertical(|ui| {
            ui.set_width(total_w);
            ui.add(Label::new(RichText::new(title).strong().size(13.5).color(p.text)).wrap());
            if !hint.is_empty() {
                ui.add_space(2.0);
                ui.add(Label::new(RichText::new(hint).size(11.5).color(p.muted)).wrap());
            }
            ui.add_space(8.0);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                add_control(ui);
            });
        });
    } else {
        let left_w = (total_w - control_w - ROW_GAP).max(min_text_w);
        ui.scope(|ui| {
            // Zero item_spacing so left_w + ROW_GAP + control_w == total_w exactly.
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(left_w, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(left_w);
                        ui.add(
                            Label::new(RichText::new(title).strong().size(13.5).color(p.text))
                                .wrap(),
                        );
                        if !hint.is_empty() {
                            ui.add_space(2.0);
                            ui.add(
                                Label::new(RichText::new(hint).size(11.5).color(p.muted)).wrap(),
                            );
                        }
                    },
                );
                ui.add_space(ROW_GAP);
                ui.allocate_ui_with_layout(
                    Vec2::new(control_w, 0.0),
                    Layout::right_to_left(Align::Center),
                    |ui| {
                        add_control(ui);
                    },
                );
            });
        });
    }
}

pub fn button(
    ui: &mut Ui,
    p: Palette,
    variant: ButtonVariant,
    text: impl Into<String>,
    min_size: Vec2,
) -> Response {
    let (fg, fill, stroke, bold) = match variant {
        ButtonVariant::Primary => (Color32::WHITE, p.accent, Stroke::NONE, true),
        ButtonVariant::Secondary => (p.text, p.bg_input, Stroke::new(1.0, p.border), false),
        ButtonVariant::Danger => (Color32::WHITE, p.danger, Stroke::new(1.0, p.danger), true),
        ButtonVariant::Ghost => (p.muted, Color32::TRANSPARENT, Stroke::NONE, false),
    };
    let mut rt = RichText::new(text.into()).size(12.5).color(fg);
    if bold {
        rt = rt.strong();
    }
    let btn = egui::Button::new(rt)
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(RADIUS_CONTROL))
        .min_size(min_size);
    ui.add(btn).on_hover_cursor(CursorIcon::PointingHand)
}

pub fn chip_toggle(
    ui: &mut Ui,
    p: Palette,
    label: &str,
    selected: bool,
    min_size: Vec2,
) -> Response {
    let (fg, fill, border) = if selected {
        (Color32::WHITE, p.accent, p.accent)
    } else {
        (p.muted, p.bg_input, p.border)
    };
    let btn = egui::Button::new(RichText::new(label).strong().size(12.5).color(fg))
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(RADIUS_SMALL))
        .min_size(min_size);
    ui.add(btn).on_hover_cursor(CursorIcon::PointingHand)
}

pub fn segmented<T: PartialEq + Clone>(
    ui: &mut Ui,
    p: Palette,
    current: &mut T,
    items: &[(T, &str)],
    btn_w: f32,
) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            for (val, label) in items {
                let active = *current == *val;
                if chip_toggle(ui, p, label, active, Vec2::new(btn_w, 28.0)).clicked() {
                    *current = val.clone();
                }
            }
        });
    });
}

pub fn toggle(ui: &mut Ui, p: Palette, on: &mut bool) -> Response {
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

pub fn pill(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) -> Response {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(RADIUS_SMALL))
        .inner_margin(egui::Margin::symmetric(9, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.5).strong().color(fg));
        })
        .response
}

pub fn option_card(ui: &mut Ui, p: Palette, selected: bool, title: &str, desc: &str) -> bool {
    let bg = if selected { p.accent_soft } else { p.bg_input };
    let stroke = if selected {
        Stroke::new(1.4, p.accent)
    } else {
        Stroke::new(1.0, p.border)
    };
    let resp = egui::Frame::new()
        .fill(bg)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(RADIUS_CONTROL))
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
                    ui.add(Label::new(RichText::new(title).strong().size(13.0).color(p.text)).wrap());
                    ui.add(Label::new(RichText::new(desc).size(11.5).color(p.muted)).wrap());
                });
            });
        })
        .response;
    ui.interact(resp.rect, resp.id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .clicked()
}

pub fn progress_bar(ui: &mut Ui, p: Palette, fraction: f32, fill_color: Color32) {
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

fn draw_chevron_icon(
    ui: &Ui,
    rect: Rect,
    visuals: &egui::style::WidgetVisuals,
    is_open: bool,
) {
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

fn select_row(ui: &mut Ui, p: Palette, selected: bool, label: &str) -> bool {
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
            ui.painter()
                .rect_filled(rect, CornerRadius::same(RADIUS_SMALL), bg);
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

pub fn select<T: PartialEq + Clone>(
    ui: &mut Ui,
    p: Palette,
    id: &str,
    width: f32,
    current: &mut T,
    selected_label: &str,
    items: impl IntoIterator<Item = (T, String)>,
) -> Response {
    ui.allocate_ui(Vec2::new(width, 32.0), |ui| {
        ui.spacing_mut().button_padding = Vec2::new(10.0, 6.0);
        let popup_mod = StyleModifier::new(move |style| {
            style.spacing.item_spacing = Vec2::new(0.0, 2.0);
            style.visuals.widgets.noninteractive.bg_fill = p.bg_card;
            style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
            style.visuals.menu_corner_radius = CornerRadius::same(RADIUS_CONTROL);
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
