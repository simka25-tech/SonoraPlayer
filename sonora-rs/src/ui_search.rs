use crate::model::Song;
use crate::theme::Palette;
use crate::widgets::{self, SongRowCtx};
use crate::icons::Icon;
use crate::{App, Detail, Msg};
use egui::Vec2;

impl App {
    pub fn search_screen(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        ui.add_space(18.0);
        ui.horizontal(|ui| {
            ui.add_space(24.0);
            ui.label(egui::RichText::new("Поиск").size(26.0).color(pal.fg).strong());
        });
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.add_space(24.0);
            let w = ui.available_width().min(560.0) - 24.0;
            let edit = egui::TextEdit::singleline(&mut self.search_query)
                .hint_text("Название, исполнитель, альбом…")
                .desired_width(w)
                .font(egui::FontId::proportional(15.0));
            let resp = ui.add_sized([w, 38.0], edit);
            if self.search_focus {
                resp.request_focus();
                self.search_focus = false;
            }
            if resp.changed() {
                self.run_search();
            }
        });
        ui.add_space(12.0);

        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal(|ui| ui.add_space(24.0));
            if self.search_loading {
                ui.vertical_centered(|ui| {
                    ui.add_space(40.0);
                    ui.label(egui::RichText::new("Ищем…").size(14.0).color(pal.fg_dim));
                });
                return;
            }
            let Some(res) = self.search_result.clone() else {
                ui.vertical_centered(|ui| {
                    ui.add_space(60.0);
                    let (row, _) = ui.allocate_exact_size(egui::Vec2::new(ui.available_width(), 48.0), egui::Sense::hover());
                let ir = egui::Rect::from_center_size(row.center(), Vec2::splat(48.0));
                    crate::icons::draw(ui.painter(), Icon::Search, ir, pal.fg_faint, 2.0);
                    ui.add_space(54.0);
                    ui.label(egui::RichText::new("Начните вводить — результаты появятся здесь").size(13.5).color(pal.fg_dim));
                });
                return;
            };
            if res.is_empty() && !self.search_query.trim().is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("Ничего не найдено").size(14.0).color(pal.fg_dim));
                });
                return;
            }

            // исполнители
            if !res.artists.is_empty() {
                widgets::section_header(ui, "Исполнители", pal, None);
                let mut open: Option<String> = None;
                for a in res.artists.iter().take(5) {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), egui::Sense::click());
                    let hover_t = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.08);
                    if hover_t > 0.0 {
                        ui.painter().rect_filled(rect, 8, pal.bg_hover.gamma_multiply(hover_t));
                    }
                    let ir = egui::Rect::from_center_size(rect.min + Vec2::new(22.0, 18.0), Vec2::splat(20.0));
                    crate::icons::draw(ui.painter(), Icon::Artist, ir, pal.fg_dim, 1.5);
                    ui.painter().text(rect.min + Vec2::new(42.0, 18.0), egui::Align2::LEFT_CENTER, &a.name, egui::FontId::proportional(14.0), pal.fg);
                    if resp.clicked() {
                        open = Some(a.name.clone());
                    }
                }
                if let Some(a) = open {
                    self.open_detail(Detail::Artist(a));
                }
                ui.add_space(12.0);
            }

            // альбомы
            if !res.albums.is_empty() {
                widgets::section_header(ui, "Альбомы", pal, None);
                ui.add_space(6.0);
                let width = ui.available_width() - 24.0;
                let card_size = 130.0f32;
                let per_row = ((width / (card_size + 14.0)).floor() as usize).max(2);
                let mut open: Option<crate::model::Album> = None;
                let albums: Vec<_> = res.albums.iter().take(per_row).cloned().collect();
                egui::Grid::new("search-albums").num_columns(per_row).spacing([14.0, 16.0]).show(ui, |ui| {
                    for (i, album) in albums.iter().enumerate() {
                        let key = self.cover_key_album(album);
                        let r = widgets::card(self, ui, key, card_size, &album.name, &album.artist, pal, Icon::Album);
                        if r.clicked() {
                            open = Some(album.clone());
                        }
                        if (i + 1) % per_row == 0 {
                            ui.end_row();
                        }
                    }
                });
                if let Some(a) = open {
                    self.open_detail(Detail::Album(a));
                }
                ui.add_space(12.0);
            }

            // треки
            if !res.songs.is_empty() {
                widgets::section_header(ui, "Треки", pal, None);
                ui.add_space(4.0);
                let cur_st = self.player.read();
                let cur_id = cur_st.current.as_ref().map(|c| c.id.clone());
                let playing = cur_st.is_playing;
                let songs = res.songs.clone();
                let mut play_at: Option<usize> = None;
                let mut fav_for: Option<Song> = None;
                let mut menu_for: Option<Song> = None;
                for (i, song) in songs.iter().enumerate() {
                    let is_cur = cur_id.as_ref() == Some(&song.id);
                    let is_fav = self.store.is_favorite(&song.id);
                    let (resp, menu, fav) = widgets::song_row(ui, song, &SongRowCtx {
                        index: None,
                        show_album: true,
                        is_current: is_cur,
                        is_playing: is_cur && playing,
                        is_favorite: is_fav,
                        pal,
                    });
                    if resp.clicked() {
                        play_at = Some(i);
                    }
                    if fav {
                        fav_for = Some(song.clone());
                    }
                    if menu {
                        menu_for = Some(song.clone());
                    }
                }
                if let Some(i) = play_at {
                    self.play(songs.clone(), i, false);
                }
                if let Some(s) = fav_for {
                    self.store.toggle_favorite(&s);
                }
                if let Some(s) = menu_for {
                    self.open_song_menu(s);
                }
            }
            ui.add_space(40.0);
        });
    }

    fn run_search(&mut self) {
        let q = self.search_query.trim().to_string();
        if q.is_empty() {
            self.search_result = None;
            self.search_loading = false;
            return;
        }
        self.search_loading = true;
        if self.mode_demo {
            let tx = self.tx.clone();
            std::thread::spawn(move || {
                let found = crate::demo::search_archive(&q).unwrap_or_default();
                let res = crate::model::SearchResult {
                    songs: Vec::new(),
                    albums: found.iter().map(|oa| oa.to_album()).collect(),
                    artists: Vec::new(),
                };
                tx.send(Msg::SearchResults { query: q, result: res }).ok();
            });
            return;
        }
        let Some(api) = self.api.clone() else { return };
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            match api.search(&q) {
                Ok(result) => tx.send(Msg::SearchResults { query: q, result }).ok(),
                Err(_) => {
                    tx.send(Msg::SearchResults {
                        query: q,
                        result: crate::model::SearchResult::default(),
                    })
                    .ok()
                }
            };
        });
    }
}
