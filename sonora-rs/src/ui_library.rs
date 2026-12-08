use crate::icons::Icon;
use crate::model::Song;
use crate::theme::Palette;
use crate::widgets::{self, SongRowCtx};
use crate::{App, Detail};
use egui::Vec2;

impl App {
    pub fn library_screen(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        ui.add_space(18.0);
        ui.horizontal(|ui| {
            ui.add_space(24.0);
            ui.label(egui::RichText::new("Медиатека").size(26.0).color(pal.fg).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(24.0);
                if crate::ui_home::chip_button(ui, "Обновить", pal.bg_card, pal) {
                    self.library_loaded = false;
                    self.songs.clear();
                    self.load_library();
                }
            });
        });
        ui.add_space(10.0);

        // вкладки
        let tabs = ["Треки", "Альбомы", "Исполнители", "Избранное"];
        ui.horizontal(|ui| {
            ui.add_space(24.0);
            for (i, t) in tabs.iter().enumerate() {
                let active = self.library_tab == i;
                let resp = tab_item(ui, t, active, pal);
                if resp {
                    self.library_tab = i;
                }
                ui.add_space(6.0);
            }
        });
        ui.add_space(8.0);

        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal(|ui| ui.add_space(24.0));
            match self.library_tab {
                0 => self.songs_tab(ui, pal),
                1 => self.albums_tab(ui, pal),
                2 => self.artists_tab(ui, pal),
                _ => self.favorites_tab(ui, pal),
            }
            ui.add_space(40.0);
        });
    }

    fn songs_tab(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        if self.songs.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(60.0);
                ui.label(egui::RichText::new(if self.library_loading { "Загрузка медиатеки…" } else { "Треков не найдено" }).size(14.0).color(pal.fg_dim));
            });
            return;
        }
        let cur_st = self.player.read();
        let cur_id = cur_st.current.as_ref().map(|c| c.id.clone());
        let playing = cur_st.is_playing;
        let songs = self.songs.clone();
        let total = songs.len();
        let mut play_at: Option<usize> = None;
        let mut fav_for: Option<Song> = None;
        let mut menu_for: Option<Song> = None;

        // виртуализация egui: show_rows для больших библиотек
        let row_h = 52.0;
        egui::ScrollArea::vertical()
            .id_salt("songs-inner")
            .auto_shrink([false, false])
            .show_rows(ui, row_h, total, |ui, range| {
                for i in range {
                    let song = &songs[i];
                    let is_cur = cur_id.as_ref() == Some(&song.id);
                    let is_fav = self.store.is_favorite(&song.id);
                    let (resp, menu, fav) = widgets::song_row(ui, song, &SongRowCtx {
                        index: Some(i),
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
            });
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

    fn albums_tab(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let width = ui.available_width() - 24.0;
        let card_size = 140.0f32;
        let per_row = ((width / (card_size + 14.0)).floor() as usize).max(2);
        let albums = self.albums.clone();
        if albums.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(8.0);
                ui.label(egui::RichText::new("Альбомов не найдено").size(14.0).color(pal.fg_dim));
            });
            return;
        }
        let mut open: Option<crate::model::Album> = None;
        egui::Grid::new("albums-lib").num_columns(per_row).spacing([14.0, 18.0]).show(ui, |ui| {
            for (i, album) in albums.iter().enumerate() {
                let key = self.cover_key_album(album);
                let sub = if album.year > 0 { format!("{} · {}", album.artist, album.year) } else { album.artist.clone() };
                let r = widgets::card(self, ui, key, card_size, &album.name, &sub, pal, Icon::Album);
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
    }

    fn artists_tab(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let width = ui.available_width() - 24.0;
        let card_size = 132.0f32;
        let per_row = ((width / (card_size + 14.0)).floor() as usize).max(2);
        let artists = self.artists.clone();
        if artists.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(8.0);
                ui.label(egui::RichText::new("Исполнителей не найдено").size(14.0).color(pal.fg_dim));
            });
            return;
        }
        let mut open: Option<String> = None;
        egui::Grid::new("artists-lib").num_columns(per_row).spacing([14.0, 18.0]).show(ui, |ui| {
            for (i, artist) in artists.iter().enumerate() {
                // обложка исполнителя — обложка первого альбома его треков (пока без неё)
                let r = widgets::card(self, ui, None, card_size, &artist.name, "", pal, Icon::Artist);
                if r.clicked() {
                    open = Some(artist.name.clone());
                }
                if (i + 1) % per_row == 0 {
                    ui.end_row();
                }
            }
        });
        if let Some(a) = open {
            self.open_detail(Detail::Artist(a));
        }
    }

    fn favorites_tab(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let favs = self.store.data.read().unwrap().favorites.clone();
        if favs.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(60.0);
                let (row, _) = ui.allocate_exact_size(egui::Vec2::new(ui.available_width(), 48.0), egui::Sense::hover());
                let ir = egui::Rect::from_center_size(row.center(), Vec2::splat(48.0));
                crate::icons::draw(ui.painter(), crate::icons::Icon::Heart, ir, pal.fg_faint, 2.0);
                ui.add_space(8.0);
                ui.label(egui::RichText::new("Нажимайте ♥ рядом с треком — и он появится здесь").size(13.5).color(pal.fg_dim));
            });
            return;
        }
        ui.horizontal(|ui| {
            if crate::ui_home::chip_button(ui, "Играть всё", pal.accent, pal) {
                self.play(favs.clone(), 0, false);
            }
            ui.add_space(8.0);
            if crate::ui_home::chip_button(ui, "Перемешать", pal.bg_card, pal) {
                self.play(favs.clone(), 0, true);
            }
        });
        ui.add_space(8.0);
        let cur_st = self.player.read();
        let cur_id = cur_st.current.as_ref().map(|c| c.id.clone());
        let playing = cur_st.is_playing;
        let mut play_at: Option<usize> = None;
        let mut fav_for: Option<Song> = None;
        let mut menu_for: Option<Song> = None;
        for (i, song) in favs.iter().enumerate() {
            let is_cur = cur_id.as_ref() == Some(&song.id);
            let (resp, menu, fav) = widgets::song_row(ui, song, &SongRowCtx {
                index: Some(i),
                show_album: true,
                is_current: is_cur,
                is_playing: is_cur && playing,
                is_favorite: true,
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
            self.play(favs.clone(), i, false);
        }
        if let Some(s) = fav_for {
            self.store.toggle_favorite(&s);
        }
        if let Some(s) = menu_for {
            self.open_song_menu(s);
        }
    }
}

fn tab_item(ui: &mut egui::Ui, label: &str, active: bool, pal: &Palette) -> bool {
    let galley = ui.painter().layout_no_wrap(label.to_string(), egui::FontId::proportional(13.5), pal.fg);
    let w = galley.size().x + 28.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, 34.0), egui::Sense::click());
    let hover_t = ui.ctx().animate_bool_with_time(response.id, response.hovered(), 0.1);
    let sel_t = ui.ctx().animate_bool_with_time(response.id.with("sel"), active, 0.15);
    let bg = crate::lerp_color(pal.bg_hover.gamma_multiply(hover_t * 0.7), pal.accent.gamma_multiply(0.16), sel_t);
    ui.painter().rect_filled(rect, 17, bg);
    let col = crate::lerp_color(pal.fg_dim, pal.accent, sel_t.max(if active { 1.0 } else { 0.0 }));
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(13.5), col);
    response.clicked()
}
