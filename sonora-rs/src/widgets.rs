use crate::icons::{self, Icon};
use crate::model::{fmt_duration, Song};
use crate::theme::Palette;
use crate::{App, CoverState};
use egui::{Color32, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};

/// Обложка со скруглением, shimmer-загрузкой и плавным появлением.
pub fn cover_image(
    app: &mut App,
    ui: &mut Ui,
    key: Option<String>,
    size: f32,
    radius: u8,
    pal: &Palette,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let painter = ui.painter();

    let state_ready = match &key {
        Some(k) => matches!(app.covers.map.get(k), Some(CoverState::Ready(_))),
        None => false,
    };

    if !state_ready {
        // плейсхолдер с нотой и shimmer
        painter.rect_filled(rect, radius, pal.bg_card);
        let shimmer = (app.shimmer_t * 0.8).fract();
        let grad_x = rect.min.x + rect.width() * (shimmer * 1.6 - 0.3);
        let w = rect.width() * 0.25;
        let grad = Rect::from_min_size(Pos2::new(grad_x - w * 0.5, rect.min.y), Vec2::new(w, rect.height()));
        painter.rect_filled(grad, radius, Color32::from_white_alpha(if pal.dark { 8 } else { 20 }));
        let ir = Rect::from_center_size(rect.center(), Vec2::splat(size * 0.4));
        icons::draw(painter, Icon::Note, ir, pal.fg_faint, 2.0);
    }

    if let Some(k) = key {
        let mut loaded_img: Option<egui::TextureId> = None;
        let mut need_request = false;
        match app.covers.map.get(&k) {
            Some(CoverState::Ready(tex)) => loaded_img = Some(tex.id()),
            Some(CoverState::Failed) => {}
            Some(CoverState::Loading) => {}
            None => need_request = true,
        }
        if need_request {
            app.cover(&k);
        }
        if let Some(tex_id) = loaded_img {
            let uv = Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0));
            painter.image(tex_id, rect, uv, Color32::WHITE);
            // скругление маской не поддерживается напрямую — рисуем рамку поверх
            painter.rect_stroke(rect, radius, Stroke::new(1.0, pal.border), egui::StrokeKind::Inside);
        }
    }
    response
}

/// Обложка, загруженная заранее (для плеера — без allocate).
pub fn paint_cover_rounded(
    painter: &egui::Painter,
    tex: egui::TextureId,
    rect: Rect,
) {
    let uv = Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0));
    painter.image(tex, rect, uv, Color32::WHITE);
}

pub struct SongRowCtx<'a> {
    pub index: Option<usize>,
    pub show_album: bool,
    pub is_current: bool,
    pub is_playing: bool,
    pub is_favorite: bool,
    pub pal: &'a Palette,
}

/// Строка трека с ховер-анимацией. Возвращает (response, menu_clicked, fav_clicked, double_clicked).
pub fn song_row(
    ui: &mut Ui,
    song: &Song,
    ctx: &SongRowCtx,
) -> (Response, bool, bool) {
    let width = ui.available_width();
    let h = 52.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, h), Sense::click());
    let pal = ctx.pal;
    let hovered = response.hovered();
    let hover_t = ui.ctx().animate_bool_with_time(response.id, hovered, 0.1);

    if hover_t > 0.0 {
        ui.painter().rect_filled(
            rect,
            8,
            pal.bg_hover.gamma_multiply(0.55 * hover_t),
        );
    }
    if ctx.is_current {
        ui.painter().rect_filled(rect, 8, pal.accent.gamma_multiply(0.12));
    }

    let mut x = rect.min.x + 12.0;
    let cy = rect.center().y;

    // номер / индикатор воспроизведения
    if ctx.is_current {
        let ir = Rect::from_center_size(Pos2::new(x + 10.0, cy), Vec2::splat(18.0));
        icons::draw(ui.painter(), if ctx.is_playing { Icon::Pause } else { Icon::Play }, ir, pal.accent, 1.6);
    } else if let Some(i) = ctx.index {
        ui.painter().text(
            Pos2::new(x + 10.0, cy),
            egui::Align2::CENTER_CENTER,
            format!("{}", i + 1),
            egui::FontId::proportional(12.0),
            pal.fg_faint,
        );
    }
    x += 30.0;

    // название и исполнитель
    let title_w = if ctx.show_album { width * 0.38 } else { width * 0.52 } ;
    let title_col = if ctx.is_current { pal.accent } else { pal.fg };
    ui.painter().text(
        Pos2::new(x + 8.0, cy - 9.0),
        egui::Align2::LEFT_CENTER,
        truncate(&song.title, 46),
        egui::FontId::proportional(14.0),
        title_col,
    );
    ui.painter().text(
        Pos2::new(x + 8.0, cy + 10.0),
        egui::Align2::LEFT_CENTER,
        truncate(song.display_artist(), 46),
        egui::FontId::proportional(12.0),
        pal.fg_dim,
    );

    // альбом
    if ctx.show_album {
        ui.painter().text(
            Pos2::new(rect.min.x + width * 0.52, cy),
            egui::Align2::LEFT_CENTER,
            truncate(&song.album, 30),
            egui::FontId::proportional(12.0),
            pal.fg_faint,
        );
    }

    // избранное
    let fav_rect = Rect::from_center_size(Pos2::new(rect.max.x - 92.0, cy), Vec2::splat(28.0));
    let fav_resp = ui.interact(fav_rect, response.id.with("fav"), Sense::click());
    let fav_visible = ctx.is_favorite || hovered;
    if fav_visible {
        let fr = Rect::from_center_size(fav_rect.center(), Vec2::splat(17.0));
        icons::draw(
            ui.painter(),
            if ctx.is_favorite { Icon::HeartFill } else { Icon::Heart },
            fr,
            if ctx.is_favorite { pal.accent } else { pal.fg_dim },
            1.5,
        );
    }

    // длительность
    ui.painter().text(
        Pos2::new(rect.max.x - 56.0, cy),
        egui::Align2::RIGHT_CENTER,
        fmt_duration(song.duration_ms),
        egui::FontId::proportional(12.0),
        pal.fg_faint,
    );

    // меню ⋮
    let menu_rect = Rect::from_center_size(Pos2::new(rect.max.x - 22.0, cy), Vec2::splat(28.0));
    let menu_resp = ui.interact(menu_rect, response.id.with("menu"), Sense::click());
    if hovered || menu_resp.hovered() {
        let mr = Rect::from_center_size(menu_rect.center(), Vec2::splat(16.0));
        icons::draw(ui.painter(), Icon::Dots, mr, pal.fg_dim, 1.5);
    }

    (response, menu_resp.clicked(), fav_resp.clicked())
}

pub fn truncate(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max {
        s.to_string()
    } else {
        format!("{}…", chars.iter().take(max - 1).collect::<String>())
    }
}

/// Карточка альбома/плейлиста для сетки.
pub fn card(
    app: &mut App,
    ui: &mut Ui,
    key: Option<String>,
    size: f32,
    title: &str,
    subtitle: &str,
    pal: &Palette,
    icon_fallback: Icon,
) -> Response {
    let w = size;
    let h = size + 44.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let hover_t = ui.ctx().animate_bool_with_time(response.id, response.hovered(), 0.12);

    let cover_rect = Rect::from_min_size(rect.min, Vec2::splat(size));
    // тень при наведении
    if hover_t > 0.0 {
        let shadow = cover_rect.translate(Vec2::new(0.0, 3.0 * hover_t)).expand(2.0 * hover_t);
        ui.painter().rect_filled(shadow, 14, Color32::from_black_alpha((60.0 * hover_t) as u8));
    }
    let scale = 1.0 - hover_t * 0.02;
    let cr = Rect::from_center_size(cover_rect.center(), Vec2::splat(size * scale));
    cover_image_at(app, ui, key, cr, 12, pal, icon_fallback);

    // кнопка play поверх при наведении
    if hover_t > 0.3 {
        let c = Pos2::new(cr.max.x - 26.0, cr.max.y - 26.0);
        ui.painter().circle_filled(c, 17.0 * hover_t, pal.accent);
        let ir = Rect::from_center_size(c, Vec2::splat(18.0 * hover_t));
        icons::draw(ui.painter(), Icon::Play, ir, Color32::WHITE, 1.8);
    }

    ui.painter().text(
        Pos2::new(rect.min.x + 2.0, cover_rect.max.y + 12.0),
        egui::Align2::LEFT_CENTER,
        truncate(title, 22),
        egui::FontId::proportional(13.5),
        pal.fg,
    );
    ui.painter().text(
        Pos2::new(rect.min.x + 2.0, cover_rect.max.y + 30.0),
        egui::Align2::LEFT_CENTER,
        truncate(subtitle, 24),
        egui::FontId::proportional(11.5),
        pal.fg_dim,
    );
    response
}

pub fn cover_image_at(
    app: &mut App,
    ui: &mut Ui,
    key: Option<String>,
    rect: Rect,
    radius: u8,
    pal: &Palette,
    fallback: Icon,
) {
    let painter = ui.painter();
    let mut tex: Option<egui::TextureId> = None;
    if let Some(k) = &key {
        match app.covers.map.get(k) {
            Some(CoverState::Ready(t)) => tex = Some(t.id()),
            None => {
                app.cover(k);
            }
            _ => {}
        }
    }
    if let Some(t) = tex {
        paint_cover_rounded(painter, t, rect);
        painter.rect_stroke(rect, radius, Stroke::new(1.0, Color32::from_black_alpha(30)), egui::StrokeKind::Inside);
    } else {
        painter.rect_filled(rect, radius, pal.bg_card);
        let ir = Rect::from_center_size(rect.center(), Vec2::splat(rect.width() * 0.35));
        icons::draw(painter, fallback, ir, pal.fg_faint, 2.0);
    }
}

/// Крупная кнопка с текстом.
pub fn primary_button(ui: &mut Ui, text: &str, pal: &Palette, enabled: bool) -> Response {
    let size = Vec2::new(ui.available_width().min(340.0), 44.0);
    let (rect, response) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    let hover_t = ui.ctx().animate_bool_with_time(response.id, response.hovered(), 0.1);
    let bg = if enabled {
        crate::lerp_color(pal.accent, crate::theme::lighten(pal.accent, 1.15), hover_t)
    } else {
        pal.accent.gamma_multiply(0.4)
    };
    ui.painter().rect_filled(rect, 12, bg);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        egui::FontId::proportional(15.0),
        Color32::WHITE,
    );
    response
}

pub fn section_header(ui: &mut Ui, title: &str, pal: &Palette, action: Option<(&str, &mut bool)>) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(title).size(19.0).color(pal.fg).strong());
        if let Some((label, _)) = action {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let r = ui.add(egui::Button::new(egui::RichText::new(label).size(12.5).color(pal.accent)).frame(false));
                if r.clicked() {
                    clicked = true;
                }
            });
        }
    });
    clicked
}
