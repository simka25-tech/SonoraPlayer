use crate::model::{fmt_duration_long, Song};
use crate::theme::Palette;
use crate::widgets::{self, SongRowCtx};
use crate::icons::Icon;
use crate::App;
use egui::{Pos2, Rect, Vec2};

impl App {
    pub fn stats_screen(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                ui.add_space(24.0);
                ui.label(egui::RichText::new("Статистика").size(26.0).color(pal.fg).strong());
            });
            ui.add_space(14.0);
            ui.horizontal(|ui| ui.add_space(24.0));

            let stats = self.store.data.read().unwrap().stats.clone();
            if stats.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(70.0);
                    let (row, _) = ui.allocate_exact_size(egui::Vec2::new(ui.available_width(), 52.0), egui::Sense::hover());
                let ir = Rect::from_center_size(row.center(), Vec2::splat(52.0));
                    crate::icons::draw(ui.painter(), Icon::Stats, ir, pal.fg_faint, 2.0);
                    ui.add_space(56.0);
                    ui.label(egui::RichText::new("Слушайте музыку — статистика появится здесь").size(14.0).color(pal.fg_dim));
                });
                return;
            }

            let week_ms = 7 * 24 * 3600 * 1000i64;
            let now = crate::model::now_unix();
            let week: Vec<_> = stats.iter().filter(|s| now - s.last_played < week_ms).collect();
            let week_time: i64 = week.iter().map(|s| s.total_ms.max(s.song.duration_ms * s.count as i64 / s.count.max(1) as i64)).sum();
            let total_time: i64 = stats.iter().map(|s| s.total_ms.max(s.song.duration_ms)).sum();
            let total_plays: u32 = stats.iter().map(|s| s.count).sum();

            // карточки-счётчики
            ui.horizontal(|ui| {
                stat_card(ui, "За неделю", &fmt_duration_long(week_time), pal);
                ui.add_space(12.0);
                stat_card(ui, "Всего прослушано", &fmt_duration_long(total_time), pal);
                ui.add_space(12.0);
                stat_card(ui, "Воспроизведений", &format!("{}", total_plays), pal);
            });
            ui.add_space(22.0);

            let width = ui.available_width() - 24.0;

            // топ треков
            let mut top_songs: Vec<_> = stats.clone();
            top_songs.sort_by_key(|s| -(s.count as i64));
            top_songs.truncate(10);
            widgets::section_header(ui, "Топ треков", pal, None);
            ui.add_space(6.0);
            let max_count = top_songs.first().map(|s| s.count).unwrap_or(1).max(1);
            let songs: Vec<Song> = top_songs.iter().map(|s| s.song.clone()).collect();
            let cur_st = self.player.read();
            let cur_id = cur_st.current.as_ref().map(|c| c.id.clone());
            let playing = cur_st.is_playing;
            let mut play_at: Option<usize> = None;
            for (i, st) in top_songs.iter().enumerate() {
                let song = &st.song;
                let is_cur = cur_id.as_ref() == Some(&song.id);
                let (resp, _m, _f) = widgets::song_row(ui, song, &SongRowCtx {
                    index: Some(i),
                    show_album: false,
                    is_current: is_cur,
                    is_playing: is_cur && playing,
                    is_favorite: self.store.is_favorite(&song.id),
                    pal,
                });
                // полоска популярности
                let bar_w = width * 0.18 * (st.count as f32 / max_count as f32);
                let bar_rect = Rect::from_min_size(
                    Pos2::new(resp.rect.min.x + resp.rect.width() * 0.52, resp.rect.center().y - 3.0),
                    Vec2::new(bar_w.max(4.0), 6.0),
                );
                ui.painter().rect_filled(bar_rect, 3, pal.accent.gamma_multiply(0.5));
                if resp.clicked() {
                    play_at = Some(i);
                }
            }
            if let Some(i) = play_at {
                self.play(songs.clone(), i, false);
            }
            ui.add_space(20.0);

            // топ исполнителей и альбомов
            let mut artist_count: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
            let mut album_count: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
            for s in &stats {
                let a = s.song.display_artist().to_string();
                if !a.is_empty() {
                    *artist_count.entry(a).or_insert(0) += s.count;
                }
                if !s.song.album.is_empty() {
                    *album_count.entry(s.song.album.clone()).or_insert(0) += s.count;
                }
            }
            let mut artists: Vec<_> = artist_count.into_iter().collect();
            artists.sort_by_key(|(_, c)| -(*c as i64));
            artists.truncate(5);
            let mut albums: Vec<_> = album_count.into_iter().collect();
            albums.sort_by_key(|(_, c)| -(*c as i64));
            albums.truncate(5);

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(width * 0.48);
                    widgets::section_header(ui, "Топ исполнителей", pal, None);
                    ui.add_space(4.0);
                    let max = artists.first().map(|(_, c)| *c).unwrap_or(1).max(1);
                    for (name, count) in &artists {
                        rank_row(ui, name, *count, max, pal);
                    }
                });
                ui.add_space(16.0);
                ui.vertical(|ui| {
                    widgets::section_header(ui, "Топ альбомов", pal, None);
                    ui.add_space(4.0);
                    let max = albums.first().map(|(_, c)| *c).unwrap_or(1).max(1);
                    for (name, count) in &albums {
                        rank_row(ui, name, *count, max, pal);
                    }
                });
            });
            ui.add_space(40.0);
        });
    }
}

fn stat_card(ui: &mut egui::Ui, title: &str, value: &str, pal: &Palette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(200.0, 86.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 16, pal.bg_panel);
    ui.painter().rect_stroke(rect, 16, egui::Stroke::new(1.0, pal.border), egui::StrokeKind::Inside);
    ui.painter().text(
        rect.min + Vec2::new(18.0, 26.0),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(12.5),
        pal.fg_dim,
    );
    ui.painter().text(
        rect.min + Vec2::new(18.0, 56.0),
        egui::Align2::LEFT_CENTER,
        value,
        egui::FontId::proportional(21.0),
        pal.accent,
    );
}

fn rank_row(ui: &mut egui::Ui, name: &str, count: u32, max: u32, pal: &Palette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), egui::Sense::hover());
    let cy = rect.center().y;
    ui.painter().text(
        Pos2::new(rect.min.x + 4.0, cy),
        egui::Align2::LEFT_CENTER,
        widgets::truncate(name, 24),
        egui::FontId::proportional(13.0),
        pal.fg,
    );
    let bar_max_w = rect.width() * 0.4;
    let bw = bar_max_w * (count as f32 / max as f32);
    let bx = rect.max.x - 46.0 - bar_max_w;
    ui.painter().rect_filled(
        Rect::from_min_size(Pos2::new(bx, cy - 3.0), Vec2::new(bw.max(4.0), 6.0)),
        3,
        pal.accent.gamma_multiply(0.55),
    );
    ui.painter().text(
        Pos2::new(rect.max.x - 4.0, cy),
        egui::Align2::RIGHT_CENTER,
        format!("{}", count),
        egui::FontId::proportional(12.0),
        pal.fg_dim,
    );
    ui.add_space(2.0);
}
