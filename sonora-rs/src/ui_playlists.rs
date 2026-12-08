use crate::icons::{self, Icon};
use crate::model::Song;
use crate::theme::Palette;
use crate::widgets::{self, SongRowCtx};
use crate::{App, Detail};
use egui::Vec2;

impl App {
    pub fn playlists_screen(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        ui.add_space(18.0);
        ui.horizontal(|ui| {
            ui.add_space(24.0);
            ui.label(egui::RichText::new("Плейлисты").size(26.0).color(pal.fg).strong());
        });
        ui.add_space(12.0);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal(|ui| ui.add_space(24.0));
            // карточка создания
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                ui.add(egui::TextEdit::singleline(&mut self.new_playlist_name).hint_text("Название нового плейлиста").desired_width(240.0));
                if crate::ui_home::chip_button(ui, "Создать", pal.accent, pal) && !self.new_playlist_name.trim().is_empty() {
                    let name = self.new_playlist_name.trim().to_string();
                    self.new_playlist_name.clear();
                    let id = self.create_playlist(&name);
                    self.open_detail(Detail::Playlist(id));
                }
            });
            ui.add_space(16.0);

            let playlists = self.store.data.read().unwrap().playlists.clone();
            if playlists.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(8.0);
                    let (row, _) = ui.allocate_exact_size(egui::Vec2::new(ui.available_width(), 52.0), egui::Sense::hover());
                let ir = egui::Rect::from_center_size(row.center(), Vec2::splat(52.0));
                    icons::draw(ui.painter(), Icon::Playlist, ir, pal.fg_faint, 2.0);
                    ui.add_space(56.0);
                    ui.label(egui::RichText::new("Плейлистов пока нет — создайте первый").size(14.0).color(pal.fg_dim));
                    ui.label(egui::RichText::new("Плейлисты хранятся локально на этом компьютере").size(12.0).color(pal.fg_faint));
                });
                return;
            }

            let width = ui.available_width() - 24.0;
            let card_size = 140.0f32;
            let per_row = ((width / (card_size + 14.0)).floor() as usize).max(2);
            let mut open: Option<String> = None;
            let mut delete: Option<String> = None;
            egui::Grid::new("pl-grid").num_columns(per_row).spacing([14.0, 18.0]).show(ui, |ui| {
                for (i, pl) in playlists.iter().enumerate() {
                    let n = pl.songs.len();
                    let sub = format!("{} {}", n, tracks_word(n));
                    let cover_key = pl.songs.first().and_then(|s| self.cover_key_song(s));
                    let r = widgets::card(self, ui, cover_key, card_size, &pl.name, &sub, pal, Icon::Playlist);
                    if r.clicked() {
                        open = Some(pl.id.clone());
                    }
                    r.context_menu(|ui| {
                        if ui.button("Удалить плейлист").clicked() {
                            delete = Some(pl.id.clone());
                            ui.close_menu();
                        }
                        if ui.button("Переименовать").clicked() {
                            self.rename_playlist = Some((pl.id.clone(), pl.name.clone()));
                            ui.close_menu();
                        }
                    });
                    if (i + 1) % per_row == 0 {
                        ui.end_row();
                    }
                }
            });
            if let Some(id) = open {
                self.open_detail(Detail::Playlist(id));
            }
            if let Some(id) = delete {
                self.store.update(|d| d.playlists.retain(|p| p.id != id));
            }
            ui.add_space(40.0);
        });

        // диалог переименования
        if let Some((id, mut name)) = self.rename_playlist.clone() {
            let mut close = false;
            egui::Window::new("Переименовать плейлист")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ui.ctx(), |ui| {
                    let r = ui.add(egui::TextEdit::singleline(&mut name).desired_width(220.0));
                    if r.changed() {
                        if let Some((rid, _)) = &mut self.rename_playlist {
                            *self.rename_playlist.as_mut().unwrap() = (rid.clone(), name.clone());
                        }
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Сохранить").clicked() {
                            self.store.update(|d| {
                                if let Some(p) = d.playlists.iter_mut().find(|p| p.id == id) {
                                    p.name = name.clone();
                                }
                            });
                            close = true;
                        }
                        if ui.button("Отмена").clicked() {
                            close = true;
                        }
                    });
                });
            if close {
                self.rename_playlist = None;
            }
        }
    }

    pub fn playlist_detail_screen(&mut self, ui: &mut egui::Ui, pal: &Palette, id: &str) {
        let playlist = self.store.data.read().unwrap().playlists.iter().find(|p| p.id == id).cloned();
        let Some(pl) = playlist else {
            self.detail_stack.pop();
            return;
        };
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.add_space(16.0);
                if icons::icon_button(ui, Icon::Back, 36.0, pal.fg, pal.bg_hover).clicked() {
                    self.detail_stack.pop();
                }
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(&pl.name).size(24.0).color(pal.fg).strong());
                    ui.label(egui::RichText::new(format!("{} {}", pl.songs.len(), tracks_word(pl.songs.len()))).size(13.0).color(pal.fg_dim));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(24.0);
                    if !pl.songs.is_empty() {
                        if crate::ui_home::chip_button(ui, "Играть", pal.accent, pal) {
                            self.play(pl.songs.clone(), 0, false);
                        }
                        ui.add_space(8.0);
                        if crate::ui_home::chip_button(ui, "Перемешать", pal.bg_card, pal) {
                            self.play(pl.songs.clone(), 0, true);
                        }
                    }
                });
            });
            ui.add_space(14.0);
            ui.horizontal(|ui| ui.add_space(24.0));

            let cur_st = self.player.read();
            let cur_id = cur_st.current.as_ref().map(|c| c.id.clone());
            let playing = cur_st.is_playing;
            let songs = pl.songs.clone();
            let mut play_at: Option<usize> = None;
            let mut remove: Option<usize> = None;
            for (i, song) in songs.iter().enumerate() {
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
                    self.store.toggle_favorite(song);
                }
                if menu {
                    remove = Some(i);
                }
            }
            if let Some(i) = play_at {
                self.play(songs.clone(), i, false);
            }
            if let Some(i) = remove {
                self.store.update(|d| {
                    if let Some(p) = d.playlists.iter_mut().find(|p| p.id == id) {
                        if i < p.songs.len() {
                            p.songs.remove(i);
                        }
                    }
                });
            }
            if songs.is_empty() {
                ui.add_space(8.0);
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("Плейлист пуст").size(14.0).color(pal.fg_dim));
                    ui.label(egui::RichText::new("Добавляйте треки через меню ⋮ → в плейлист").size(12.0).color(pal.fg_faint));
                });
            }
            ui.add_space(40.0);
        });
    }
}

pub fn tracks_word(n: usize) -> &'static str {
    let n10 = n % 10;
    let n100 = n % 100;
    if n10 == 1 && n100 != 11 {
        "трек"
    } else if (2..=4).contains(&n10) && !(12..=14).contains(&n100) {
        "трека"
    } else {
        "треков"
    }
}

pub fn _unused(_: Song) {}
