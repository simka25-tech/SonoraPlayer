use crate::icons::{self, Icon};
use crate::model::fmt_duration;
use crate::player::{PlayerCmd, RepeatMode};
use crate::theme::Palette;
use crate::widgets;
use crate::{App, CoverState};
use egui::{Color32, Pos2, Rect, Sense, Vec2};

impl App {
    pub fn player_bar(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let st = self.player.read();
        let h = ui.max_rect();
        ui.add_space(4.0);

        // верхняя часть: тонкий прогресс-бар во всю ширину
        let bar_rect = Rect::from_min_size(h.min + Vec2::new(0.0, -1.0), Vec2::new(h.width(), 3.0));
        let dur = st.duration_ms.max(1) as f32;
        let frac = (st.position_ms as f32 / dur).clamp(0.0, 1.0);
        ui.painter().rect_filled(bar_rect, 2, pal.bg_hover);
        if st.current.is_some() {
            let pw = bar_rect.width() * frac;
            ui.painter().rect_filled(Rect::from_min_size(bar_rect.min, Vec2::new(pw, 3.0)), 2, pal.accent);
        }
        // кликабельный прогресс
        let seek_rect = Rect::from_min_size(h.min + Vec2::new(0.0, -4.0), Vec2::new(h.width(), 12.0));
        let seek_resp = ui.interact(seek_rect, egui::Id::new("seekbar"), Sense::click_and_drag());
        if (seek_resp.clicked() || seek_resp.dragged()) && st.current.is_some() {
            if let Some(pos) = seek_resp.interact_pointer_pos() {
                let f = ((pos.x - seek_rect.min.x) / seek_rect.width()).clamp(0.0, 1.0);
                self.player.send(PlayerCmd::SeekTo((f * dur) as i64));
            }
        }

        ui.horizontal(|ui| {
            ui.add_space(14.0);
            // обложка + название — клик открывает полный экран
            let cover_size = 52.0f32;
            let cur_key = st.current.as_ref().and_then(|s| self.cover_key_song(s));
            let cov_rect = Rect::from_min_size(ui.cursor().min + Vec2::new(0.0, 2.0), Vec2::splat(cover_size));
            widgets::cover_image_at(self, ui, cur_key, cov_rect, 10, pal, Icon::Note);
            let cov_resp = ui.interact(cov_rect, egui::Id::new("bar-cover"), Sense::click());
            ui.allocate_rect(cov_rect, Sense::hover());
            ui.add_space(10.0);

            let mut open_np = cov_resp.clicked();
            ui.vertical(|ui| {
                ui.add_space(6.0);
                if let Some(song) = &st.current {
                    let title = ui.add(egui::Label::new(egui::RichText::new(widgets::truncate(&song.title, 34)).size(13.5).color(pal.fg)).sense(Sense::click()));
                    let artist = ui.add(egui::Label::new(egui::RichText::new(widgets::truncate(song.display_artist(), 34)).size(11.5).color(pal.fg_dim)).sense(Sense::click()));
                    if title.clicked() || artist.clicked() {
                        open_np = true;
                    }
                } else {
                    ui.label(egui::RichText::new("Ничего не играет").size(13.0).color(pal.fg_faint));
                    ui.label(egui::RichText::new("Выберите трек в медиатеке").size(11.0).color(pal.fg_faint));
                }
            });
            if open_np {
                self.now_playing_open = !self.now_playing_open;
            }

            // избранное рядом с названием
            if let Some(song) = st.current.clone() {
                let is_fav = self.store.is_favorite(&song.id);
                let r = icons::icon_button(ui, if is_fav { Icon::HeartFill } else { Icon::Heart }, 30.0, if is_fav { pal.accent } else { pal.fg_dim }, pal.bg_hover);
                if r.clicked() {
                    self.store.toggle_favorite(&song);
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(14.0);
                // громкость
                let vol_icon = if st.muted || st.volume == 0.0 { Icon::Mute } else { Icon::Volume };
                if icons::icon_button(ui, vol_icon, 32.0, pal.fg_dim, pal.bg_hover).clicked() {
                    self.player.send(PlayerCmd::ToggleMute);
                }
                let mut vol = st.volume;
                let slider = egui::Slider::new(&mut vol, 0.0..=1.0).show_value(false).trailing_fill(true);
                let sr = ui.add_sized([90.0, 18.0], slider);
                if sr.changed() {
                    self.player.send(PlayerCmd::SetVolume(vol));
                    self.store.update(|d| d.settings.volume = vol);
                }
                ui.add_space(6.0);
                // очередь
                let qr = icons::icon_button(ui, Icon::Queue, 32.0, if self.queue_open { pal.accent } else { pal.fg_dim }, pal.bg_hover);
                if qr.clicked() {
                    self.queue_open = !self.queue_open;
                }
                // таймер сна
                let sleep_active = st.sleep_ends_at.is_some();
                let sr2 = icons::icon_button(ui, Icon::Sleep, 32.0, if sleep_active { pal.accent } else { pal.fg_dim }, pal.bg_hover);
                if sr2.clicked() {
                    self.sleep_dialog = true;
                }

                // время
                ui.add_space(6.0);
                ui.label(egui::RichText::new(format!("{} / {}", fmt_duration(st.position_ms), fmt_duration(st.duration_ms))).size(11.0).color(pal.fg_faint));
                ui.add_space(14.0);

                // транспорт
                if icons::icon_button(ui, Icon::Next, 38.0, pal.fg, pal.bg_hover).clicked() {
                    self.player.send(PlayerCmd::Next);
                }
                ui.add_space(4.0);
                let playing = st.is_playing;
                let big = icons::round_button(ui, if st.buffering { Icon::Clock } else if playing { Icon::Pause } else { Icon::Play }, 44.0, pal.accent, Color32::WHITE);
                if big.clicked() {
                    self.player.send(PlayerCmd::Toggle);
                }
                ui.add_space(4.0);
                if icons::icon_button(ui, Icon::Prev, 38.0, pal.fg, pal.bg_hover).clicked() {
                    self.player.send(PlayerCmd::Prev);
                }
                ui.add_space(10.0);
                // shuffle/repeat
                let sh_col = if st.shuffle { pal.accent } else { pal.fg_faint };
                if icons::icon_button(ui, Icon::Shuffle, 32.0, sh_col, pal.bg_hover).clicked() {
                    self.player.send(PlayerCmd::ToggleShuffle);
                }
                let (ricon, rcol) = match st.repeat {
                    RepeatMode::Off => (Icon::Repeat, pal.fg_faint),
                    RepeatMode::All => (Icon::Repeat, pal.accent),
                    RepeatMode::One => (Icon::RepeatOne, pal.accent),
                };
                if icons::icon_button(ui, ricon, 32.0, rcol, pal.bg_hover).clicked() {
                    self.player.send(PlayerCmd::CycleRepeat);
                }
                ui.add_space(4.0);
            });
        });
    }

    /// Полноэкранный плеер с анимированным появлением.
    pub fn now_playing_overlay(&mut self, ctx: &egui::Context, pal: &Palette) {
        let t = ctx.animate_bool_with_time(egui::Id::new("np-anim"), self.now_playing_open, 0.25);
        if t <= 0.001 {
            return;
        }
        let screen = ctx.screen_rect();
        let ease = crate::ease_in_out(t);
        let offset_y = screen.height() * (1.0 - ease);
        let rect = screen.translate(Vec2::new(0.0, offset_y));

        egui::Area::new(egui::Id::new("now-playing"))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_max_width(rect.width());
                let painter = ui.painter();
                painter.rect_filled(rect, 0, pal.bg);
                // градиентный акцент сверху
                let grad = Rect::from_min_size(rect.min, Vec2::new(rect.width(), rect.height() * 0.5));
                painter.rect_filled(grad, 0, pal.accent.gamma_multiply(0.07));

                let st = self.player.read();
                let mut close = false;

                // верхняя строка
                let top_rect = Rect::from_min_size(rect.min + Vec2::new(20.0, 16.0), Vec2::new(rect.width() - 40.0, 40.0));
                let close_rect = Rect::from_center_size(Pos2::new(top_rect.min.x + 20.0, top_rect.center().y), Vec2::splat(36.0));
                let cr = ui.interact(close_rect, egui::Id::new("np-close"), Sense::click());
                icons::draw(painter, Icon::Back, close_rect.shrink(8.0), pal.fg_dim, 1.8);
                // поворачиваем стрелку вниз визуально не можем — используем текст
                painter.text(
                    Pos2::new(top_rect.center().x, top_rect.center().y),
                    egui::Align2::CENTER_CENTER,
                    "Сейчас играет",
                    egui::FontId::proportional(14.0),
                    pal.fg_dim,
                );
                if cr.clicked() {
                    close = true;
                }

                let Some(song) = st.current.clone() else {
                    if close {
                        self.now_playing_open = false;
                    }
                    return;
                };

                // обложка по центру
                let cover_size = (rect.width().min(rect.height()) * 0.42).min(340.0);
                let center_x = rect.center().x;
                let cover_y = rect.min.y + 90.0;
                let cov_rect = Rect::from_center_size(Pos2::new(center_x, cover_y + cover_size / 2.0), Vec2::splat(cover_size));
                // тень
                painter.rect_filled(cov_rect.translate(Vec2::new(0.0, 10.0)), 20, Color32::from_black_alpha(70));
                let cur_key = self.cover_key_song(&song);
                let mut tex: Option<egui::TextureId> = None;
                if let Some(k) = &cur_key {
                    if let Some(CoverState::Ready(t)) = self.covers.map.get(k) {
                        tex = Some(t.id());
                    } else {
                        self.cover(k);
                    }
                }
                if let Some(tid) = tex {
                    widgets::paint_cover_rounded(painter, tid, cov_rect);
                    painter.rect_stroke(cov_rect, 16, egui::Stroke::new(1.0, Color32::from_white_alpha(20)), egui::StrokeKind::Inside);
                } else {
                    painter.rect_filled(cov_rect, 16, pal.bg_card);
                    icons::draw(painter, Icon::Note, cov_rect.shrink(cover_size * 0.3), pal.fg_faint, 3.0);
                }

                // текст
                let ty = cov_rect.max.y + 28.0;
                painter.text(
                    Pos2::new(center_x, ty),
                    egui::Align2::CENTER_CENTER,
                    widgets::truncate(&song.title, 40),
                    egui::FontId::proportional(22.0),
                    pal.fg,
                );
                painter.text(
                    Pos2::new(center_x, ty + 26.0),
                    egui::Align2::CENTER_CENTER,
                    format!("{} · {}", song.display_artist(), song.album),
                    egui::FontId::proportional(14.0),
                    pal.fg_dim,
                );

                // прогресс
                let prog_w = (rect.width() * 0.6).min(520.0);
                let prog_rect = Rect::from_center_size(Pos2::new(center_x, ty + 64.0), Vec2::new(prog_w, 20.0));
                let resp = ui.interact(prog_rect, egui::Id::new("np-seek"), Sense::click_and_drag());
                let dur = st.duration_ms.max(1) as f32;
                let frac = (st.position_ms as f32 / dur).clamp(0.0, 1.0);
                let line_y = prog_rect.center().y;
                painter.rect_filled(
                    Rect::from_center_size(Pos2::new(center_x, line_y), Vec2::new(prog_w, 4.0)),
                    2,
                    pal.bg_hover,
                );
                painter.rect_filled(
                    Rect::from_min_size(Pos2::new(prog_rect.min.x, line_y - 2.0), Vec2::new(prog_w * frac, 4.0)),
                    2,
                    pal.accent,
                );
                let knob_x = prog_rect.min.x + prog_w * frac;
                painter.circle_filled(Pos2::new(knob_x, line_y), 7.0, pal.accent);
                painter.circle_filled(Pos2::new(knob_x, line_y), 3.5, Color32::WHITE);
                if resp.clicked() || resp.dragged() {
                    if let Some(p) = resp.interact_pointer_pos() {
                        let f = ((p.x - prog_rect.min.x) / prog_w).clamp(0.0, 1.0);
                        self.player.send(PlayerCmd::SeekTo((f * dur) as i64));
                    }
                }
                painter.text(
                    Pos2::new(prog_rect.min.x, line_y + 16.0),
                    egui::Align2::LEFT_CENTER,
                    fmt_duration(st.position_ms),
                    egui::FontId::proportional(11.0),
                    pal.fg_faint,
                );
                painter.text(
                    Pos2::new(prog_rect.max.x, line_y + 16.0),
                    egui::Align2::RIGHT_CENTER,
                    fmt_duration(st.duration_ms),
                    egui::FontId::proportional(11.0),
                    pal.fg_faint,
                );

                // транспортные кнопки — интерактивные области через ui
                let btn_y = line_y + 58.0;
                let mut ui_rect = Rect::from_min_size(Pos2::new(center_x - 220.0, btn_y - 30.0), Vec2::new(440.0, 70.0));
                ui_rect = ui_rect.intersect(rect);
                ui.scope_builder(egui::UiBuilder::new().max_rect(ui_rect), |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing.x = 18.0;
                        let sh_col = if st.shuffle { pal.accent } else { pal.fg_faint };
                        if icons::icon_button(ui, Icon::Shuffle, 38.0, sh_col, pal.bg_hover).clicked() {
                            self.player.send(PlayerCmd::ToggleShuffle);
                        }
                        if icons::icon_button(ui, Icon::Prev, 46.0, pal.fg, pal.bg_hover).clicked() {
                            self.player.send(PlayerCmd::Prev);
                        }
                        let big = icons::round_button(ui, if st.is_playing { Icon::Pause } else { Icon::Play }, 64.0, pal.accent, Color32::WHITE);
                        if big.clicked() {
                            self.player.send(PlayerCmd::Toggle);
                        }
                        if icons::icon_button(ui, Icon::Next, 46.0, pal.fg, pal.bg_hover).clicked() {
                            self.player.send(PlayerCmd::Next);
                        }
                        let (ricon, rcol) = match st.repeat {
                            RepeatMode::Off => (Icon::Repeat, pal.fg_faint),
                            RepeatMode::All => (Icon::Repeat, pal.accent),
                            RepeatMode::One => (Icon::RepeatOne, pal.accent),
                        };
                        if icons::icon_button(ui, ricon, 38.0, rcol, pal.bg_hover).clicked() {
                            self.player.send(PlayerCmd::CycleRepeat);
                        }
                    });
                });

                // ESC закрывает
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    close = true;
                }
                if close {
                    self.now_playing_open = false;
                }
            });
    }

    /// Панель очереди справа.
    pub fn queue_overlay(&mut self, ctx: &egui::Context, pal: &Palette) {
        let t = ctx.animate_bool_with_time(egui::Id::new("queue-anim"), self.queue_open, 0.2);
        if t <= 0.001 {
            return;
        }
        let screen = ctx.screen_rect();
        let w = 340.0;
        let ease = crate::ease_in_out(t);
        let x = screen.max.x - w * ease;
        let rect = Rect::from_min_max(Pos2::new(x, screen.min.y), screen.max - Vec2::new(0.0, 78.0));

        egui::Area::new(egui::Id::new("queue-panel"))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                let painter = ui.painter();
                painter.rect_filled(rect, 0, pal.bg_panel);
                painter.line_segment([rect.left_top(), rect.left_bottom()], egui::Stroke::new(1.0, pal.border));

                ui.scope_builder(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(12.0, 8.0))), |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Очередь").size(17.0).color(pal.fg).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icons::icon_button(ui, Icon::Close, 28.0, pal.fg_dim, pal.bg_hover).clicked() {
                                self.queue_open = false;
                            }
                            let clear = ui.add(egui::Button::new(egui::RichText::new("Очистить").size(11.5).color(pal.fg_dim)).frame(false));
                            if clear.clicked() {
                                self.player.send(PlayerCmd::ClearQueue);
                            }
                        });
                    });
                    ui.add_space(6.0);
                    let st = self.player.read();
                    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                        let mut play_at: Option<usize> = None;
                        let mut remove_at: Option<usize> = None;
                        for (i, song) in st.queue.iter().enumerate() {
                            let is_cur = i == st.index;
                            let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::click());
                            let hover_t = ui.ctx().animate_bool_with_time(response.id, response.hovered(), 0.08);
                            if is_cur {
                                ui.painter().rect_filled(rect, 8, pal.accent.gamma_multiply(0.14));
                            } else if hover_t > 0.0 {
                                ui.painter().rect_filled(rect, 8, pal.bg_hover.gamma_multiply(hover_t));
                            }
                            let cy = rect.center().y;
                            ui.painter().text(
                                Pos2::new(rect.min.x + 8.0, cy - 8.0),
                                egui::Align2::LEFT_CENTER,
                                widgets::truncate(&song.title, 30),
                                egui::FontId::proportional(13.0),
                                if is_cur { pal.accent } else { pal.fg },
                            );
                            ui.painter().text(
                                Pos2::new(rect.min.x + 8.0, cy + 9.0),
                                egui::Align2::LEFT_CENTER,
                                widgets::truncate(song.display_artist(), 30),
                                egui::FontId::proportional(11.0),
                                pal.fg_dim,
                            );
                            if response.hovered() && !is_cur {
                                let xr = Rect::from_center_size(Pos2::new(rect.max.x - 18.0, cy), Vec2::splat(24.0));
                                let xresp = ui.interact(xr, response.id.with("del"), Sense::click());
                                icons::draw(ui.painter(), Icon::Close, xr.shrink(7.0), pal.fg_faint, 1.4);
                                if xresp.clicked() {
                                    remove_at = Some(i);
                                }
                            }
                            if response.double_clicked() {
                                play_at = Some(i);
                            }
                        }
                        if let Some(i) = play_at {
                            self.player.send(PlayerCmd::PlayAt(i));
                        }
                        if let Some(i) = remove_at {
                            self.player.send(PlayerCmd::RemoveAt(i));
                        }
                        if st.queue.is_empty() {
                            ui.add_space(30.0);
                            ui.vertical_centered(|ui| {
                                ui.label(egui::RichText::new("Очередь пуста").size(13.0).color(pal.fg_faint));
                            });
                        }
                    });
                });
            });
    }

    pub fn overlays(&mut self, ctx: &egui::Context, pal: &Palette) {
        self.now_playing_overlay(ctx, pal);
        self.queue_overlay(ctx, pal);
        self.update_dialog(ctx, pal);
        self.playlist_picker_dialog(ctx, pal);
        self.delete_dialog(ctx, pal);
        self.sleep_dialog_ui(ctx, pal);
    }

    fn sleep_dialog_ui(&mut self, ctx: &egui::Context, pal: &Palette) {
        if !self.sleep_dialog {
            return;
        }
        let mut open = self.sleep_dialog;
        egui::Window::new("Таймер сна")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(egui::RichText::new("Остановить воспроизведение через:").color(pal.fg_dim).size(13.0));
                ui.add_space(8.0);
                let mut pick: Option<i64> = None;
                let mut eot = false;
                let mut off = false;
                for (label, mins) in [("15 минут", 15i64), ("30 минут", 30), ("45 минут", 45), ("1 час", 60)] {
                    if ui.button(egui::RichText::new(label).size(13.5)).clicked() {
                        pick = Some(mins);
                    }
                }
                if ui.button(egui::RichText::new("В конце трека").size(13.5)).clicked() {
                    eot = true;
                }
                ui.separator();
                if ui.button(egui::RichText::new("Выключить таймер").size(13.0).color(pal.danger)).clicked() {
                    off = true;
                }
                if let Some(m) = pick {
                    let end = crate::model::now_unix() + m * 60_000;
                    self.player.send(PlayerCmd::SleepTimer(Some(end), false));
                    self.sleep_dialog = false;
                }
                if eot {
                    self.player.send(PlayerCmd::SleepTimer(None, true));
                    self.sleep_dialog = false;
                }
                if off {
                    self.player.send(PlayerCmd::SleepTimer(None, false));
                    self.sleep_dialog = false;
                }
            });
        if !open {
            self.sleep_dialog = false;
        }
    }

    fn delete_dialog(&mut self, ctx: &egui::Context, pal: &Palette) {
        let Some(song) = self.delete_song.clone() else { return };
        let mut confirm = false;
        let mut cancel = false;
        egui::Window::new("Удалить трек?")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_max_width(360.0);
                ui.label(egui::RichText::new(format!("«{} — {}» будет удалён с сервера безвозвратно.", song.display_artist(), song.title)).size(13.5).color(pal.fg));
                ui.add_space(6.0);
                ui.label(egui::RichText::new("Файл удаляется через File Station. Отменить действие нельзя.").size(12.0).color(pal.danger));
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if ui.button(egui::RichText::new("Отмена").size(13.5)).clicked() {
                        cancel = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let btn = egui::Button::new(egui::RichText::new("Удалить безвозвратно").size(13.5).color(Color32::WHITE)).fill(pal.danger);
                        if ui.add(btn).clicked() {
                            confirm = true;
                        }
                    });
                });
            });
        if cancel {
            self.delete_song = None;
        }
        if confirm {
            if let Some(api) = self.api.clone() {
                let path = song.path.clone();
                let tx = self.tx.clone();
                std::thread::spawn(move || {
                    let r = api.delete_file(&path).map_err(|e| e.to_string());
                    tx.send(crate::Msg::DeleteResult(r)).ok();
                });
            }
        }
    }

    fn playlist_picker_dialog(&mut self, ctx: &egui::Context, pal: &Palette) {
        if !self.playlist_dialog_open {
            return;
        }
        let Some(song) = self.playlist_dialog_song.clone() else {
            self.playlist_dialog_open = false;
            return;
        };
        let mut close = false;
        egui::Window::new(format!("«{}»", widgets::truncate(&song.title, 24)))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_max_width(320.0);
                let mut action: Option<PlaylistAction> = None;
                if ui.button(egui::RichText::new("▶  Играть сейчас").size(13.5)).clicked() {
                    action = Some(PlaylistAction::PlayNow);
                }
                if ui.button(egui::RichText::new("⏭  Играть следующим").size(13.5)).clicked() {
                    action = Some(PlaylistAction::PlayNext);
                }
                ui.separator();
                ui.label(egui::RichText::new("В плейлист:").size(12.5).color(pal.fg_dim));
                let playlists = self.store.data.read().unwrap().playlists.clone();
                for pl in &playlists {
                    if ui.button(egui::RichText::new(format!("＋  {}", pl.name)).size(13.5)).clicked() {
                        action = Some(PlaylistAction::AddTo(pl.id.clone()));
                    }
                }
                if playlists.is_empty() {
                    ui.label(egui::RichText::new("Плейлистов пока нет").size(12.0).color(pal.fg_faint));
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.new_playlist_name).hint_text("Новый плейлист").desired_width(180.0));
                    if ui.button("Создать").clicked() && !self.new_playlist_name.trim().is_empty() {
                        let name = self.new_playlist_name.trim().to_string();
                        self.new_playlist_name.clear();
                        let id = self.create_playlist(&name);
                        action = Some(PlaylistAction::AddTo(id));
                    }
                });
                if self.can_delete_songs() && !song.path.is_empty() {
                    ui.separator();
                    if ui.button(egui::RichText::new("🗑  Удалить с NAS…").size(13.5).color(pal.danger)).clicked() {
                        action = Some(PlaylistAction::Delete);
                    }
                }
                ui.add_space(6.0);
                if ui.button("Закрыть").clicked() {
                    close = true;
                }
                if let Some(act) = action {
                    match act {
                        PlaylistAction::PlayNow => {
                            self.play(vec![song.clone()], 0, false);
                        }
                        PlaylistAction::PlayNext => {
                            self.player.send(PlayerCmd::PlayNext(song.clone()));
                        }
                        PlaylistAction::AddTo(pid) => {
                            self.store.update(|d| {
                                if let Some(p) = d.playlists.iter_mut().find(|p| p.id == pid) {
                                    if !p.songs.iter().any(|s| s.id == song.id) {
                                        p.songs.push(song.clone());
                                    }
                                }
                            });
                        }
                        PlaylistAction::Delete => {
                            self.delete_song = Some(song.clone());
                        }
                    }
                    close = true;
                }
            });
        if close {
            self.playlist_dialog_open = false;
            self.playlist_dialog_song = None;
        }
    }

    fn update_dialog(&mut self, ctx: &egui::Context, pal: &Palette) {
        let Some(info) = self.update.info.clone() else { return };
        if self.update.dismissed {
            return;
        }
        let mut close = false;
        let mut download = false;
        let mut restart = false;
        egui::Window::new(format!("Обновление {}", info.version))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_max_width(420.0);
                ui.label(egui::RichText::new("Доступна новая версия Sonora").size(15.0).color(pal.fg).strong());
                ui.add_space(6.0);
                if !info.notes.is_empty() {
                    egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                        ui.label(egui::RichText::new(&info.notes).size(12.5).color(pal.fg_dim));
                    });
                }
                ui.add_space(10.0);
                if self.update.downloading {
                    ui.label(egui::RichText::new(format!("Загрузка… {}%", (self.update.progress * 100.0) as i32)).size(13.0).color(pal.fg));
                    ui.add(egui::ProgressBar::new(self.update.progress).corner_radius(4).fill(pal.accent));
                } else if self.update.done_path.is_some() {
                    ui.label(egui::RichText::new("Обновление загружено!").size(13.5).color(pal.accent));
                    ui.add_space(6.0);
                    #[cfg(target_os = "windows")]
                    let hint = "Запустится установщик — следуйте инструкциям.";
                    #[cfg(all(unix, not(target_os = "macos")))]
                    let hint = "Приложение будет заменено и перезапущено.";
                    #[cfg(target_os = "macos")]
                    let hint = "Распакуйте архив и замените приложение.";
                    ui.label(egui::RichText::new(hint).size(12.0).color(pal.fg_dim));
                    ui.add_space(8.0);
                    if ui.button(egui::RichText::new("Установить и перезапустить").size(14.0)).clicked() {
                        restart = true;
                    }
                } else if let Some(err) = &self.update.error {
                    ui.label(egui::RichText::new(format!("Ошибка: {}", err)).size(12.5).color(pal.danger));
                } else {
                    ui.horizontal(|ui| {
                        if ui.button(egui::RichText::new("Обновить").size(14.0)).clicked() {
                            download = true;
                        }
                        if ui.button(egui::RichText::new("Позже").size(13.0)).clicked() {
                            close = true;
                        }
                    });
                }
            });
        if download {
            self.start_update_download();
        }
        if restart {
            self.apply_update_and_restart();
        }
        if close {
            self.update.dismissed = true;
        }
    }

    fn apply_update_and_restart(&mut self) {
        let Some(path) = self.update.done_path.clone() else { return };
        #[cfg(target_os = "windows")]
        {
            // запускаем установщик и выходим — Inno сам заменит файлы
            std::process::Command::new(&path).spawn().ok();
            std::process::exit(0);
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            // распаковываем поверх установки и перезапускаем
            if let Ok(exe) = std::env::current_exe() {
                if let Some(dir) = exe.parent().and_then(|p| p.parent()) {
                    let tmp = std::env::temp_dir().join("sonora-update-x");
                    std::fs::create_dir_all(&tmp).ok();
                    let status = std::process::Command::new("tar")
                        .args(["xzf"])
                        .arg(&path)
                        .arg("-C")
                        .arg(&tmp)
                        .status();
                    if status.map(|s| s.success()).unwrap_or(false) {
                        // ищем каталог sonora-* с bin/sonora-bin внутри
                        if let Ok(rd) = std::fs::read_dir(&tmp) {
                            for e in rd.flatten() {
                                let inner_bin = e.path().join("bin");
                                if inner_bin.join("sonora-bin").exists() {
                                    let _ = std::process::Command::new("cp")
                                        .args(["-af"])
                                        .arg(format!("{}/.", inner_bin.display()))
                                        .arg(dir.join("bin"))
                                        .status();
                                }
                                // совместимость со старой структурой Sonora/
                                let legacy = e.path().join("Sonora");
                                if legacy.exists() {
                                    let _ = std::process::Command::new("cp")
                                        .args(["-af"])
                                        .arg(format!("{}/.", legacy.display()))
                                        .arg(dir)
                                        .status();
                                }
                            }
                        }
                        let _ = std::process::Command::new(exe).spawn();
                        std::process::exit(0);
                    }
                }
            }
            // fallback: открыть файл
            open_path(&path);
        }
        #[cfg(target_os = "macos")]
        {
            open_path(&path);
        }
    }

    pub fn can_delete_songs(&self) -> bool {
        !self.mode_demo && self.api.as_ref().map(|a| a.can_delete()).unwrap_or(false)
    }
}

enum PlaylistAction {
    PlayNow,
    PlayNext,
    AddTo(String),
    Delete,
}

pub fn open_path(p: &std::path::Path) {
    #[cfg(target_os = "windows")]
    std::process::Command::new("cmd").args(["/C", "start", "", &p.to_string_lossy()]).spawn().ok();
    #[cfg(target_os = "macos")]
    std::process::Command::new("open").arg(p).spawn().ok();
    #[cfg(all(unix, not(target_os = "macos")))]
    std::process::Command::new("xdg-open").arg(p).spawn().ok();
}
