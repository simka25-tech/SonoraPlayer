use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use std::f32::consts::PI;

#[derive(Clone, Copy, PartialEq)]
pub enum Icon {
    Play,
    Pause,
    Next,
    Prev,
    Shuffle,
    Repeat,
    RepeatOne,
    Heart,
    HeartFill,
    Search,
    Home,
    Library,
    Playlist,
    Settings,
    Stats,
    Download,
    Trash,
    Plus,
    Clock,
    Volume,
    Mute,
    Close,
    Back,
    Dots,
    Note,
    Artist,
    Album,
    Check,
    Edit,
    Queue,
    Sleep,
}

/// Рисует иконку по центру rect. size — высота/ширина в пикселях.
pub fn draw(painter: &Painter, icon: Icon, rect: Rect, color: Color32, stroke_w: f32) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.5;
    let stroke = Stroke::new(stroke_w, color);
    let fill = color;
    let line = |p: &Painter, a: Pos2, b: Pos2| {
        p.line_segment([a, b], Stroke::new(stroke_w, color));
    };
    match icon {
        Icon::Play => {
            let w = s * 0.62;
            let h = s * 0.8;
            let pts = vec![
                c + Vec2::new(-w * 0.7, -h),
                c + Vec2::new(w, 0.0),
                c + Vec2::new(-w * 0.7, h),
            ];
            painter.add(Shape::convex_polygon(pts, fill, Stroke::NONE));
        }
        Icon::Pause => {
            let w = s * 0.28;
            let h = s * 0.75;
            let gap = s * 0.24;
            for sign in [-1.0f32, 1.0] {
                let cx = c.x + sign * (gap + w) * 0.5;
                let r = Rect::from_center_size(Pos2::new(cx, c.y), Vec2::new(w, h * 2.0));
                painter.rect_filled(r, w * 0.4, fill);
            }
        }
        Icon::Next => {
            tri(painter, c + Vec2::new(-s * 0.35, 0.0), s * 0.62, fill, false);
            let x = c.x + s * 0.62;
            painter.rect_filled(
                Rect::from_center_size(Pos2::new(x, c.y), Vec2::new(s * 0.22, s * 1.3)),
                s * 0.1,
                fill,
            );
        }
        Icon::Prev => {
            tri(painter, c + Vec2::new(s * 0.35, 0.0), s * 0.62, fill, true);
            let x = c.x - s * 0.62;
            painter.rect_filled(
                Rect::from_center_size(Pos2::new(x, c.y), Vec2::new(s * 0.22, s * 1.3)),
                s * 0.1,
                fill,
            );
        }
        Icon::Shuffle => {
            // две перекрещивающиеся дуги со стрелками
            let l = c.x - s * 0.8;
            let r = c.x + s * 0.8;
            let t = c.y - s * 0.5;
            let b = c.y + s * 0.5;
            painter.add(Shape::line(
                vec![
                    Pos2::new(l, t),
                    Pos2::new(c.x - s * 0.15, t),
                    Pos2::new(c.x + s * 0.15, b),
                    Pos2::new(r - s * 0.25, b),
                ],
                stroke,
            ));
            painter.add(Shape::line(
                vec![
                    Pos2::new(l, b),
                    Pos2::new(c.x - s * 0.15, b),
                    Pos2::new(c.x + s * 0.15, t),
                    Pos2::new(r - s * 0.25, t),
                ],
                stroke,
            ));
            arrow_head(painter, Pos2::new(r - s * 0.25, t), 0.0, s * 0.28, fill);
            arrow_head(painter, Pos2::new(r - s * 0.25, b), 0.0, s * 0.28, fill);
        }
        Icon::Repeat => {
            let r = s * 0.62;
            arc_arrow(painter, c, r, -PI * 0.1, PI * 1.1, stroke, fill, s);
            let c2 = c + Vec2::new(0.0, 0.0);
            arc_arrow(painter, c2, r, PI * 0.9, PI * 2.1 - PI * 1.0, stroke, fill, s);
        }
        Icon::RepeatOne => {
            draw(painter, Icon::Repeat, rect, color, stroke_w);
            painter.text(
                c,
                egui::Align2::CENTER_CENTER,
                "1",
                egui::FontId::proportional(s * 0.75),
                color,
            );
        }
        Icon::Heart => {
            heart_path(painter, c, s, Stroke::new(stroke_w, color), Color32::TRANSPARENT);
        }
        Icon::HeartFill => {
            heart_path(painter, c, s, Stroke::NONE, color);
        }
        Icon::Search => {
            painter.circle_stroke(c - Vec2::new(s * 0.15, s * 0.15), s * 0.5, stroke);
            let d = Vec2::new(s * 0.28, s * 0.28);
            line(painter, c + d * 0.6, c + d * 1.9);
        }
        Icon::Home => {
            let w = s * 0.85;
            let roof = c + Vec2::new(0.0, -s * 0.75);
            let left = c + Vec2::new(-w, -s * 0.05);
            let right = c + Vec2::new(w, -s * 0.05);
            painter.add(Shape::line(vec![left, roof, right], stroke));
            let bl = c + Vec2::new(-w * 0.72, -s * 0.05);
            let br = c + Vec2::new(w * 0.72, -s * 0.05);
            let bb = c + Vec2::new(0.0, s * 0.75);
            painter.add(Shape::line(
                vec![
                    bl,
                    Pos2::new(bl.x, bb.y),
                    Pos2::new(br.x, bb.y),
                    br,
                ],
                stroke,
            ));
        }
        Icon::Library => {
            // три книжки
            for (i, (_, lean)) in [(-0.55f32, 0.0f32), (0.0, 0.0), (0.55, 0.18)].iter().cloned().enumerate() {
                let x = c.x + i as f32 * s * 0.62 - s * 0.62;
                let w = s * 0.42;
                let h = s * 1.5;
                let top = c.y - h * 0.5 + lean * s * 0.3;
                let r = Rect::from_min_size(Pos2::new(x - w * 0.5, top), Vec2::new(w, h));
                painter.rect_stroke(r, 2.0, stroke, egui::StrokeKind::Inside);
            }
        }
        Icon::Playlist => {
            for i in 0..3 {
                let y = c.y - s * 0.5 + i as f32 * s * 0.5;
                line(painter, Pos2::new(c.x - s * 0.2, y), Pos2::new(c.x + s * 0.8, y));
            }
            painter.circle_filled(c + Vec2::new(-s * 0.55, s * 0.3), s * 0.32, fill);
            line(painter, c + Vec2::new(-s * 0.35, s * 0.32), c + Vec2::new(-s * 0.35, -s * 0.45));
        }
        Icon::Settings => {
            painter.circle_stroke(c, s * 0.32, stroke);
            for i in 0..8 {
                let a = i as f32 * PI / 4.0;
                let inner = c + Vec2::new(a.cos(), a.sin()) * s * 0.52;
                let outer = c + Vec2::new(a.cos(), a.sin()) * s * 0.78;
                line(painter, inner, outer);
            }
        }
        Icon::Stats => {
            for i in 0..3 {
                let x = c.x - s * 0.55 + i as f32 * s * 0.55;
                let h = s * (0.4 + 0.3 * ((i * 7 + 3) % 3) as f32) ;
                let base = c.y + s * 0.7;
                let w = s * 0.32;
                painter.rect_filled(
                    Rect::from_min_max(Pos2::new(x - w * 0.5, base - h), Pos2::new(x + w * 0.5, base)),
                    w * 0.3,
                    fill,
                );
            }
        }
        Icon::Download => {
            line(painter, c + Vec2::new(0.0, -s * 0.7), c + Vec2::new(0.0, s * 0.3));
            arrow_head(painter, c + Vec2::new(0.0, s * 0.45), PI * 0.5, s * 0.4, fill);
            line(painter, c + Vec2::new(-s * 0.7, s * 0.75), c + Vec2::new(s * 0.7, s * 0.75));
        }
        Icon::Trash => {
            let w = s * 0.55;
            let t = c.y - s * 0.25;
            let b = c.y + s * 0.7;
            line(painter, Pos2::new(c.x - s * 0.75, t), Pos2::new(c.x + s * 0.75, t));
            painter.add(Shape::line(
                vec![
                    Pos2::new(c.x - w, t),
                    Pos2::new(c.x - w * 0.8, b),
                    Pos2::new(c.x + w * 0.8, b),
                    Pos2::new(c.x + w, t),
                ],
                stroke,
            ));
            line(painter, Pos2::new(c.x - s * 0.25, t - s * 0.28), Pos2::new(c.x + s * 0.25, t - s * 0.28));
        }
        Icon::Plus => {
            line(painter, c + Vec2::new(-s * 0.6, 0.0), c + Vec2::new(s * 0.6, 0.0));
            line(painter, c + Vec2::new(0.0, -s * 0.6), c + Vec2::new(0.0, s * 0.6));
        }
        Icon::Clock => {
            painter.circle_stroke(c, s * 0.75, stroke);
            line(painter, c, c + Vec2::new(0.0, -s * 0.45));
            line(painter, c, c + Vec2::new(s * 0.32, s * 0.1));
        }
        Icon::Volume => {
            speaker(painter, c, s, fill, stroke);
            painter.add(arc_shape(c + Vec2::new(s * 0.15, 0.0), s * 0.42, -PI * 0.35, PI * 0.35, stroke));
            painter.add(arc_shape(c + Vec2::new(s * 0.15, 0.0), s * 0.75, -PI * 0.3, PI * 0.3, stroke));
        }
        Icon::Mute => {
            speaker(painter, c, s, fill, stroke);
            let x = c.x + s * 0.45;
            line(painter, Pos2::new(x - s * 0.2, c.y - s * 0.2), Pos2::new(x + s * 0.25, c.y + s * 0.25));
            line(painter, Pos2::new(x + s * 0.25, c.y - s * 0.2), Pos2::new(x - s * 0.2, c.y + s * 0.25));
        }
        Icon::Close => {
            line(painter, c + Vec2::new(-s * 0.5, -s * 0.5), c + Vec2::new(s * 0.5, s * 0.5));
            line(painter, c + Vec2::new(s * 0.5, -s * 0.5), c + Vec2::new(-s * 0.5, s * 0.5));
        }
        Icon::Back => {
            painter.add(Shape::line(
                vec![
                    c + Vec2::new(s * 0.4, -s * 0.6),
                    c + Vec2::new(-s * 0.4, 0.0),
                    c + Vec2::new(s * 0.4, s * 0.6),
                ],
                stroke,
            ));
        }
        Icon::Dots => {
            for i in [-1.0f32, 0.0, 1.0] {
                painter.circle_filled(c + Vec2::new(0.0, i * s * 0.5), stroke_w * 1.1, fill);
            }
        }
        Icon::Note => {
            painter.circle_filled(c + Vec2::new(-s * 0.3, s * 0.45), s * 0.3, fill);
            line(painter, c + Vec2::new(-s * 0.02, s * 0.45), c + Vec2::new(-s * 0.02, -s * 0.6));
            painter.add(Shape::line(
                vec![
                    c + Vec2::new(-s * 0.02, -s * 0.6),
                    c + Vec2::new(s * 0.6, -s * 0.35),
                    c + Vec2::new(s * 0.6, -s * 0.1),
                    c + Vec2::new(-s * 0.02, -s * 0.32),
                ],
                Stroke::new(stroke_w, color),
            ));
        }
        Icon::Artist => {
            painter.circle_stroke(c + Vec2::new(0.0, -s * 0.35), s * 0.33, stroke);
            painter.add(arc_shape(c + Vec2::new(0.0, s * 0.85), s * 0.62, PI, PI * 2.0, stroke));
        }
        Icon::Album => {
            painter.circle_stroke(c, s * 0.7, stroke);
            painter.circle_filled(c, s * 0.14, fill);
        }
        Icon::Check => {
            painter.add(Shape::line(
                vec![
                    c + Vec2::new(-s * 0.55, 0.0),
                    c + Vec2::new(-s * 0.1, s * 0.45),
                    c + Vec2::new(s * 0.6, -s * 0.4),
                ],
                stroke,
            ));
        }
        Icon::Edit => {
            line(painter, c + Vec2::new(-s * 0.6, s * 0.6), c + Vec2::new(s * 0.35, -s * 0.35));
            painter.add(Shape::line(
                vec![
                    c + Vec2::new(s * 0.35, -s * 0.35),
                    c + Vec2::new(s * 0.6, -s * 0.6),
                ],
                Stroke::new(stroke_w * 1.6, color),
            ));
        }
        Icon::Queue => {
            for i in 0..3 {
                let y = c.y - s * 0.45 + i as f32 * s * 0.45;
                line(painter, Pos2::new(c.x - s * 0.1, y), Pos2::new(c.x + s * 0.75, y));
                painter.circle_filled(Pos2::new(c.x - s * 0.45, y), stroke_w * 0.9, fill);
            }
        }
        Icon::Sleep => {
            // луна
            painter.add(Shape::line(vec![], Stroke::NONE));
            let pts: Vec<Pos2> = (0..=24)
                .map(|i| {
                    let a = PI * 0.25 + i as f32 / 24.0 * PI * 1.5;
                    c + Vec2::new(a.cos(), a.sin()) * s * 0.65
                })
                .collect();
            painter.add(Shape::line(pts, stroke));
        }
    }
}

fn tri(painter: &Painter, c: Pos2, s: f32, fill: Color32, flip: bool) {
    let d = if flip { -1.0 } else { 1.0 };
    let pts = vec![
        c + Vec2::new(-s * 0.6 * d, -s * 0.75),
        c + Vec2::new(s * 0.6 * d, 0.0),
        c + Vec2::new(-s * 0.6 * d, s * 0.75),
    ];
    painter.add(Shape::convex_polygon(pts, fill, Stroke::NONE));
}

fn arrow_head(painter: &Painter, tip: Pos2, angle: f32, size: f32, fill: Color32) {
    let spread = 0.5;
    let a1 = angle + PI - spread;
    let a2 = angle + PI + spread;
    let pts = vec![
        tip,
        tip + Vec2::new(a1.cos(), a1.sin()) * size,
        tip + Vec2::new(a2.cos(), a2.sin()) * size,
    ];
    painter.add(Shape::convex_polygon(pts, fill, Stroke::NONE));
}

fn arc_arrow(painter: &Painter, c: Pos2, r: f32, a0: f32, a1: f32, stroke: Stroke, fill: Color32, s: f32) {
    painter.add(arc_shape(c, r, a0, a1, stroke));
    let tip = c + Vec2::new(a1.cos(), a1.sin()) * r;
    let tangent = a1 + PI * 0.5;
    arrow_head(painter, tip, tangent, s * 0.3, fill);
}

fn arc_shape(c: Pos2, r: f32, a0: f32, a1: f32, stroke: Stroke) -> Shape {
    let n = 20;
    let pts: Vec<Pos2> = (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            c + Vec2::new(a.cos(), a.sin()) * r
        })
        .collect();
    Shape::line(pts, stroke)
}

fn heart_path(painter: &Painter, c: Pos2, s: f32, stroke: Stroke, fill: Color32) {
    // простое сердце из двух окружностей и треугольника
    let mut pts: Vec<Pos2> = Vec::new();
    let n = 32;
    for i in 0..=n {
        let t = i as f32 / n as f32 * 2.0 * PI;
        let x = 16.0 * t.sin().powi(3);
        let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
        pts.push(c + Vec2::new(x * s / 15.0 * 0.75, -y * s / 15.0 * 0.75 + s * 0.08));
    }
    if fill != Color32::TRANSPARENT {
        painter.add(Shape::convex_polygon(pts, fill, Stroke::NONE));
    } else {
        pts.push(pts[0]);
        painter.add(Shape::line(pts, stroke));
    }
}

fn speaker(painter: &Painter, c: Pos2, s: f32, fill: Color32, _stroke: Stroke) {
    let pts = vec![
        c + Vec2::new(-s * 0.8, -s * 0.22),
        c + Vec2::new(-s * 0.35, -s * 0.22),
        c + Vec2::new(s * 0.05, -s * 0.6),
        c + Vec2::new(s * 0.05, s * 0.6),
        c + Vec2::new(-s * 0.35, s * 0.22),
        c + Vec2::new(-s * 0.8, s * 0.22),
    ];
    painter.add(Shape::convex_polygon(pts, fill, Stroke::NONE));
}

/// Кнопка с нарисованной иконкой, с анимацией наведения.
pub fn icon_button(
    ui: &mut egui::Ui,
    icon: Icon,
    size: f32,
    color: Color32,
    hover_bg: Color32,
) -> egui::Response {
    let (rect, mut response) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::click());
    let hover_t = ui.ctx().animate_bool_with_time(response.id, response.hovered(), 0.12);
    if hover_t > 0.0 {
        ui.painter().circle_filled(rect.center(), size * 0.5 * hover_t, hover_bg);
    }
    let scale = 1.0 + hover_t * 0.08;
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(size * 0.62 * scale));
    draw(ui.painter(), icon, icon_rect, color, (size * 0.055).max(1.2));
    if response.clicked() {
        response.mark_changed();
    }
    response
}

/// Кнопка-иконка в круге с фоном (для транспорта плеера).
pub fn round_button(
    ui: &mut egui::Ui,
    icon: Icon,
    size: f32,
    bg: Color32,
    fg: Color32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::click());
    let hover_t = ui.ctx().animate_bool_with_time(response.id, response.hovered(), 0.12);
    let press = if response.is_pointer_button_down_on() { 0.94 } else { 1.0 };
    let r = size * 0.5 * (1.0 + hover_t * 0.05) * press;
    ui.painter().circle_filled(rect.center(), r, bg);
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(size * 0.58 * press));
    draw(ui.painter(), icon, icon_rect, fg, (size * 0.05).max(1.2));
    response
}
