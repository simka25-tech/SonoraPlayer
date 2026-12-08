use crate::icons::{self, Icon};
use crate::model::{fmt_duration, Song};
use crate::player::PlayerCmd;
use crate::theme::Palette;
use crate::widgets::{self, SongRowCtx};
use crate::{App, Detail, Screen};
use egui::{Color32, Pos2, Rect, Vec2};

impl App {
    pub fn main_ui(&mut self, ctx: &egui::Context, pal: &crate::theme::Palette) {
        let pal = pal.clone();
        // нижняя панель плеера
        let bar_h = 78.0;
        egui::TopBottomPanel::bottom("playerbar")
            .exact_height(bar_h)
            .frame(egui::Frame::new().fill(pal.bg_panel).stroke(egui::Stroke::new(1.0, pal.border)))
            .show(ctx, |ui| {
                self.player_bar(ui, &pal);
            });

        // боковая панель
        egui::SidePanel::left("sidebar")
            .exact_width(220.0)
            .frame(egui::Frame::new().fill(pal.bg).stroke(egui::Stroke::new(egui::epaint::Stroke::new(1.0, pal.border).width as f32 * 0.0, Color32::TRANSPARENT)))
            .show(ctx, |ui| {
                self.sidebar(ui, &pal);
            });

        // центр
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(pal.bg))
            .show(ctx, |ui| {
                if let Some(detail) = self.detail_stack.last().cloned() {
                    self.detail_screen(ui, &pal, &detail);
                } else {
                    match self.screen {
                        Screen::Home => self.home_screen(ui, &pal),
                        Screen::Search => self.search_screen(ui, &pal),
                        Screen::Library => self.library_screen(ui, &pal),
                        Screen::Playlists => self.playlists_screen(ui, &pal),
                        Screen::Stats => self.stats_screen(ui, &pal),
                        Screen::Settings => self.settings_screen(ui, &pal),
                    }
                }
            });

        // оверлеи
        self.overlays(ctx, &pal);
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.add_space(14.0);
            let (lr, _) = ui.allocate_exact_size(Vec2::splat(30.0), egui::Sense::hover());
            ui.painter().circle_filled(lr.center(), 15.0, pal.accent);
            icons::draw(ui.painter(), Icon::Note, lr, Color32::WHITE, 1.8);
            ui.add_space(6.0);
            ui.label(egui::RichText::new("Sonora").size(17.0).color(pal.fg).strong());
        });
        ui.add_space(18.0);

        let items: &[(Screen, Icon, &str)] = &[
            (Screen::Home, Icon::Home, "Главная"),
            (Screen::Search, Icon::Search, "Поиск"),
            (Screen::Library, Icon::Library, "Медиатека"),
            (Screen::Playlists, Icon::Playlist, "Плейлисты"),
            (Screen::Stats, Icon::Stats, "Статистика"),
            (Screen::Settings, Icon::Settings, "Настройки"),
        ];
        let mut goto: Option<Screen> = None;
        for (i, (scr, icon, label)) in items.iter().enumerate() {
            let active = std::mem::discriminant(&self.screen) == std::mem::discriminant(scr) && self.detail_stack.is_empty();
            let (rect, response) = ui.allocate_exact_size(Vec2::new(200.0, 40.0), egui::Sense::click());
            let hover_t = ui.ctx().animate_bool_with_time(response.id.with("h"), response.hovered(), 0.1);
            if active {
                ui.painter().rect_filled(rect.shrink2(Vec2::new(6.0, 2.0)), 10, pal.accent.gamma_multiply(0.16));
                // активная полоска слева
                ui.painter().rect_filled(
                    Rect::from_min_max(rect.min + Vec2::new(6.0, 8.0), rect.min + Vec2::new(9.0, 32.0)),
                    2,
                    pal.accent,
                );
            } else if hover_t > 0.0 {
                ui.painter().rect_filled(rect.shrink2(Vec2::new(6.0, 2.0)), 10, pal.bg_hover.gamma_multiply(hover_t));
            }
            let ir = Rect::from_center_size(rect.min + Vec2::new(28.0, 20.0), Vec2::splat(19.0));
            let col = if active { pal.accent } else { pal.fg_dim };
            icons::draw(ui.painter(), *icon, ir, col, 1.6);
            ui.painter().text(
                rect.min + Vec2::new(48.0, 20.0),
                egui::Align2::LEFT_CENTER,
                *label,
                egui::FontId::proportional(14.0),
                if active { pal.accent } else { pal.fg },
            );
            let _ = i;
            if response.clicked() {
                goto = Some(match scr {
                    Screen::Home => Screen::Home,
                    Screen::Search => Screen::Search,
                    Screen::Library => Screen::Library,
                    Screen::Playlists => Screen::Playlists,
                    Screen::Stats => Screen::Stats,
                    Screen::Settings => Screen::Settings,
                });
            }
        }
        if let Some(s) = goto {
            if matches!(s, Screen::Search) {
                self.search_focus = true;
            }
            self.screen = s;
            self.detail_stack.clear();
        }

        // профиль внизу
        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.add_space(16.0);
                let settings = self.store.settings();
                let emoji = if settings.profile_emoji.is_empty() { "🎧".to_string() } else { settings.profile_emoji };
                let name = if settings.profile_name.is_empty() { "Профиль".to_string() } else { settings.profile_name };
                let (pr, _) = ui.allocate_exact_size(Vec2::splat(34.0), egui::Sense::hover());
                ui.painter().circle_filled(pr.center(), 17.0, pal.bg_card);
                ui.painter().text(pr.center(), egui::Align2::CENTER_CENTER, emoji, egui::FontId::proportional(17.0), pal.fg);
                ui.add_space(8.0);
                ui.label(egui::RichText::new(widgets::truncate(&name, 14)).size(13.0).color(pal.fg_dim));
            });
        });
    }

    pub fn home_screen(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                ui.add_space(24.0);
                ui.label(egui::RichText::new("Главная").size(26.0).color(pal.fg).strong());
            });
            ui.add_space(14.0);

            let pad = 24.0;
            ui.horizontal(|ui| ui.add_space(pad));
            let width = ui.available_width() - pad;

            // быстрые действия
            ui.horizontal(|ui| {
                let lucky = big_action(ui, "Мне повезёт", "случайный микс", pal.accent, Icon::Shuffle, pal);
                if lucky {
                    let songs = self.all_songs_snapshot();
                    if !songs.is_empty() {
                        self.play(songs, 0, true);
                    }
                }
                ui.add_space(12.0);
                let all = big_action(ui, "Все треки", &format!("{} треков", self.songs_total), pal.accent, Icon::Play, pal);
                if all {
                    let songs = self.all_songs_snapshot();
                    if !songs.is_empty() {
                        self.play(songs, 0, false);
                    }
                }
            });
            ui.add_space(22.0);

            let stats = self.store.data.read().unwrap().stats.clone();
            // недавно прослушанные
            let mut recent: Vec<_> = stats.iter().cloned().collect();
            recent.sort_by_key(|s| -s.last_played);
            recent.truncate(8);
            if !recent.is_empty() {
                widgets::section_header(ui, "Недавно прослушанные", pal, None);
                ui.add_space(6.0);
                let songs: Vec<Song> = recent.iter().map(|s| s.song.clone()).collect();
                let rows: Vec<(usize, Song)> = songs.iter().take(6).cloned().enumerate().collect();
                let mut play_at: Option<usize> = None;
                let mut menu_for: Option<Song> = None;
                let mut fav_for: Option<Song> = None;
                for (i, song) in rows {
                    let cur = self.player.state.read().unwrap().current.clone();
                    let playing = self.player.state.read().unwrap().is_playing;
                    let is_cur = cur.as_ref().map(|c| c.id == song.id).unwrap_or(false);
                    let is_fav = self.store.is_favorite(&song.id);
                    let (resp, menu, fav) = widgets::song_row(ui, &song, &SongRowCtx {
                        index: None,
                        show_album: false,
                        is_current: is_cur,
                        is_playing: is_cur && playing,
                        is_favorite: is_fav,
                        pal,
                    });
                    if resp.double_clicked() || resp.clicked() {
                        play_at = Some(i);
                    }
                    if menu {
                        menu_for = Some(song.clone());
                    }
                    if fav {
                        fav_for = Some(song.clone());
                    }
                }
                if let Some(i) = play_at {
                    self.play(songs.clone(), i, false);
                }
                if let Some(s) = menu_for {
                    self.open_song_menu(s);
                }
                if let Some(s) = fav_for {
                    self.store.toggle_favorite(&s);
                }
                ui.add_space(20.0);
            }

            // чаще всего
            let mut top: Vec<_> = stats.iter().cloned().collect();
            top.sort_by_key(|s| -(s.count as i64));
            top.truncate(6);
            if !top.is_empty() {
                widgets::section_header(ui, "Чаще всего вы слушаете", pal, None);
                ui.add_space(6.0);
                let songs: Vec<Song> = top.iter().map(|s| s.song.clone()).collect();
                let rows: Vec<(usize, Song)> = songs.iter().cloned().enumerate().collect();
                let mut play_at: Option<usize> = None;
                for (i, song) in rows {
                    let cur = self.player.state.read().unwrap().current.clone();
                    let is_cur = cur.as_ref().map(|c| c.id == song.id).unwrap_or(false);
                    let playing = self.player.state.read().unwrap().is_playing;
                    let is_fav = self.store.is_favorite(&song.id);
                    let (resp, _, _) = widgets::song_row(ui, &song, &SongRowCtx {
                        index: Some(i),
                        show_album: false,
                        is_current: is_cur,
                        is_playing: is_cur && playing,
                        is_favorite: is_fav,
                        pal,
                    });
                    if resp.clicked() {
                        play_at = Some(i);
                    }
                }
                if let Some(i) = play_at {
                    self.play(songs.clone(), i, false);
                }
                ui.add_space(20.0);
            }

            // альбомы
            if !self.albums.is_empty() {
                widgets::section_header(ui, "Альбомы", pal, None);
                ui.add_space(8.0);
                let card_size = 132.0f32;
                let per_row = ((width / (card_size + 14.0)).floor() as usize).max(2);
                let mut open_album: Option<crate::model::Album> = None;
                let albums_show: Vec<_> = self.albums.iter().take(per_row * 2).cloned().collect();
                egui::Grid::new("albums-grid").num_columns(per_row).spacing([14.0, 16.0]).show(ui, |ui| {
                    for (i, album) in albums_show.iter().enumerate() {
                        let key = self.cover_key_album(album);
                        let r = widgets::card(self, ui, key, card_size, &album.name, &album.artist, pal, Icon::Album);
                        if r.clicked() {
                            open_album = Some(album.clone());
                        }
                        if (i + 1) % per_row == 0 {
                            ui.end_row();
                        }
                    }
                });
                if let Some(a) = open_album {
                    self.open_detail(Detail::Album(a));
                }
            }
            ui.add_space(40.0);
        });
    }

    fn all_songs_snapshot(&self) -> Vec<Song> {
        self.songs.clone()
    }

    pub fn open_detail(&mut self, d: Detail) {
        self.load_detail(&d);
        self.detail_stack.push(d);
    }

    pub fn open_song_menu(&mut self, song: Song) {
        self.playlist_dialog_song = Some(song);
        self.playlist_dialog_open = true;
    }
}

fn big_action(ui: &mut egui::Ui, title: &str, sub: &str, accent: Color32, icon: Icon, pal: &Palette) -> bool {
    let w = 260.0f32.min(ui.available_width() * 0.45);
    let h = 88.0f32;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::click());
    let hover_t = ui.ctx().animate_bool_with_time(response.id, response.hovered(), 0.12);
    let bg = crate::lerp_color(pal.bg_card, accent.gamma_multiply(0.25), hover_t);
    ui.painter().rect_filled(rect, 16, bg);
    ui.painter().rect_stroke(rect, 16, egui::Stroke::new(1.0, pal.border), egui::StrokeKind::Inside);
    let ir = Rect::from_center_size(rect.min + Vec2::new(44.0, h / 2.0), Vec2::splat(30.0 + hover_t * 4.0));
    icons::draw(ui.painter(), icon, ir, accent, 2.2);
    ui.painter().text(
        rect.min + Vec2::new(74.0, h / 2.0 - 12.0),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(16.0),
        pal.fg,
    );
    ui.painter().text(
        rect.min + Vec2::new(74.0, h / 2.0 + 12.0),
        egui::Align2::LEFT_CENTER,
        sub,
        egui::FontId::proportional(12.0),
        pal.fg_dim,
    );
    response.clicked()
}

impl App {
    pub fn detail_screen(&mut self, ui: &mut egui::Ui, pal: &Palette, detail: &Detail) {
        // плейлист — отдельный экран
        if let Detail::Playlist(id) = detail {
            self.playlist_detail_screen(ui, pal, id);
            return;
        }
        let key = crate::detail_key(detail);
        let songs = self.detail_data.get(&key).cloned().unwrap_or_default();
        let (title, subtitle) = match detail {
            Detail::Album(a) => (a.name.clone(), format!("{} · {}", a.artist, if a.year > 0 { a.year.to_string() } else { "".into() })),
            Detail::Artist(a) => (a.clone(), format!("{} треков", songs.len())),
            Detail::Playlist(_) => (String::new(), String::new()),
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
                    ui.label(egui::RichText::new(&title).size(24.0).color(pal.fg).strong());
                    ui.label(egui::RichText::new(&subtitle).size(13.0).color(pal.fg_dim));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(24.0);
                    if !songs.is_empty() {
                        let play_all = chip_button(ui, "Играть", pal.accent, pal);
                        if play_all {
                            self.play(songs.clone(), 0, false);
                        }
                        ui.add_space(8.0);
                        let shuf = chip_button(ui, "Перемешать", pal.bg_card, pal);
                        if shuf {
                            self.play(songs.clone(), 0, true);
                        }
                    }
                });
            });
            ui.add_space(14.0);
            ui.horizontal(|ui| ui.add_space(24.0));

            let mut play_at: Option<usize> = None;
            let cur = self.player.state.read().unwrap().current.clone();
            let playing = self.player.state.read().unwrap().is_playing;
            let mut fav_for: Option<Song> = None;
            for (i, song) in songs.iter().enumerate() {
                let is_cur = cur.as_ref().map(|c| c.id == song.id).unwrap_or(false);
                let is_fav = self.store.is_favorite(&song.id);
                let (resp, _menu, fav) = widgets::song_row(ui, song, &SongRowCtx {
                    index: Some(i),
                    show_album: matches!(detail, Detail::Artist(_)),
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
            }
            if let Some(i) = play_at {
                self.play(songs.clone(), i, false);
            }
            if let Some(s) = fav_for {
                self.store.toggle_favorite(&s);
            }
            if songs.is_empty() {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new(if self.detail_loading { "Загрузка…" } else { "Треки не найдены" }).size(14.0).color(pal.fg_dim));
                });
            }
            ui.add_space(40.0);
        });
    }
}

pub fn chip_button(ui: &mut egui::Ui, text: &str, bg: Color32, pal: &Palette) -> bool {
    let galley = ui.painter().layout_no_wrap(text.to_string(), egui::FontId::proportional(13.0), if bg == pal.accent { Color32::WHITE } else { pal.fg });
    let w = galley.size().x + 36.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, 34.0), egui::Sense::click());
    let hover_t = ui.ctx().animate_bool_with_time(response.id, response.hovered(), 0.1);
    ui.painter().rect_filled(rect, 17, crate::lerp_color(bg, crate::theme::lighten(bg, 1.2), hover_t));
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(13.0), if bg == pal.accent { Color32::WHITE } else { pal.fg });
    response.clicked()
}
