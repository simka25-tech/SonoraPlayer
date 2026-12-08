use crate::model::ThemeMode;
use crate::player::PlayerCmd;
use crate::theme::Palette;
use crate::widgets;
use crate::App;
use egui::Vec2;

impl App {
    pub fn settings_screen(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                ui.add_space(24.0);
                ui.label(egui::RichText::new("Настройки").size(26.0).color(pal.fg).strong());
            });
            ui.add_space(14.0);
            ui.horizontal(|ui| ui.add_space(24.0));
            let w = ui.available_width().min(640.0) - 24.0;

            // профиль
            section_card(ui, w, pal, "Профиль", |ui| {
                let mut settings = self.store.settings();
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Имя").size(13.0).color(pal.fg_dim));
                    let r = ui.add(egui::TextEdit::singleline(&mut settings.profile_name).desired_width(200.0).hint_text("Как вас зовут?"));
                    if r.changed() {
                        self.store.update(|d| d.settings.profile_name = settings.profile_name.clone());
                    }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Эмодзи").size(13.0).color(pal.fg_dim));
                    let r = ui.add(egui::TextEdit::singleline(&mut settings.profile_emoji).desired_width(60.0).hint_text("🎧"));
                    if r.changed() {
                        let trimmed: String = settings.profile_emoji.chars().take(2).collect();
                        self.store.update(|d| d.settings.profile_emoji = trimmed);
                    }
                });
            });
            ui.add_space(12.0);

            // внешний вид
            section_card(ui, w, pal, "Внешний вид", |ui| {
                let mut settings = self.store.settings();
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Тема").size(13.5).color(pal.fg));
                    ui.add_space(10.0);
                    for (mode, label) in [(ThemeMode::Dark, "Тёмная"), (ThemeMode::Light, "Светлая")] {
                        let active = settings.theme_mode == mode;
                        let resp = crate::ui_home::chip_button(ui, label, if active { pal.accent } else { pal.bg_card }, pal);
                        if resp {
                            self.store.update(|d| d.settings.theme_mode = mode);
                            self.pal_dark = mode == ThemeMode::Dark;
                            crate::theme::apply_style(ui.ctx(), self.pal_dark);
                        }
                        ui.add_space(4.0);
                    }
                });
                ui.add_space(8.0);
                let mut dyn_c = settings.dynamic_colors;
                if ui.checkbox(&mut dyn_c, egui::RichText::new("Цвета от обложки альбома").size(13.5).color(pal.fg)).changed() {
                    self.store.update(|d| d.settings.dynamic_colors = dyn_c);
                    if !dyn_c {
                        self.accent_target = crate::theme::DEFAULT_ACCENT;
                        self.accent_anim = 0.0;
                    }
                }
            });
            ui.add_space(12.0);

            // воспроизведение
            section_card(ui, w, pal, "Воспроизведение", |ui| {
                let settings = self.store.settings();
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Кроссфейд").size(13.5).color(pal.fg));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(egui::RichText::new(if settings.crossfade_sec == 0 { "выкл".into() } else { format!("{} с", settings.crossfade_sec) }).size(13.0).color(pal.accent));
                    });
                });
                let mut cf = settings.crossfade_sec;
                let slider = egui::Slider::new(&mut cf, 0..=12).show_value(false);
                if ui.add_sized([ui.available_width(), 20.0], slider).changed() {
                    self.store.update(|d| d.settings.crossfade_sec = cf);
                    self.player.send(PlayerCmd::SetCrossfade(cf));
                }
                ui.label(egui::RichText::new("Треки перетекают друг в друга — следующий начинает звучать поверх конца текущего").size(11.5).color(pal.fg_faint));
                ui.add_space(10.0);
                let mut tr = settings.transcode;
                if ui.checkbox(&mut tr, egui::RichText::new("Транскодирование в MP3 на сервере (для медленной сети)").size(13.0).color(pal.fg)).changed() {
                    self.store.update(|d| d.settings.transcode = tr);
                    self.setup_resolver();
                }
            });
            ui.add_space(12.0);

            // обновления
            section_card(ui, w, pal, "Обновления", |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("Версия {}", crate::updater::CURRENT_VERSION)).size(13.5).color(pal.fg));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let busy = self.update.checking;
                        if crate::ui_home::chip_button(ui, if busy { "Проверяем…" } else { "Проверить обновления" }, pal.bg_card, pal) && !busy {
                            self.check_updates(true);
                        }
                    });
                });
                if self.update.checking {
                    ui.label(egui::RichText::new("Запрос к GitHub…").size(12.0).color(pal.fg_dim));
                } else if self.update.info.is_some() {
                    ui.label(egui::RichText::new("Доступно обновление — диалог откроется автоматически").size(12.0).color(pal.accent));
                } else {
                    ui.label(egui::RichText::new("Если вышла новая версия — появится предложение обновиться").size(12.0).color(pal.fg_faint));
                }
            });
            ui.add_space(12.0);

            // подключение
            section_card(ui, w, pal, "Подключение", |ui| {
                let sess = self.store.data.read().unwrap().session.clone();
                if let Some(s) = &sess {
                    if s.mode == "demo" {
                        ui.label(egui::RichText::new("Демо-режим — музыка Creative Commons").size(13.0).color(pal.fg_dim));
                    } else {
                        ui.label(egui::RichText::new(format!("Сервер: {}", s.base_url)).size(13.0).color(pal.fg_dim));
                        ui.label(egui::RichText::new(format!("Учётная запись: {}", s.account)).size(13.0).color(pal.fg_dim));
                    }
                }
                ui.add_space(8.0);
                if crate::ui_home::chip_button(ui, "Выйти и сменить сервер", pal.bg_card, pal) {
                    self.logout();
                }
            });
            ui.add_space(12.0);

            // о программе
            section_card(ui, w, pal, "О программе", |ui| {
                ui.label(egui::RichText::new(format!("Sonora {} — клиент Synology Audio Station", crate::updater::CURRENT_VERSION)).size(13.0).color(pal.fg_dim));
                ui.label(egui::RichText::new("Переписана на Rust: мгновенный запуск, без Java, без внешних зависимостей").size(12.0).color(pal.fg_faint));
                ui.add_space(4.0);
                if ui.add(egui::Button::new(egui::RichText::new("GitHub — исходный код и релизы").size(12.5).color(pal.accent)).frame(false)).clicked() {
                    open_url("https://github.com/simka25-tech/SonoraPlayer");
                }
            });
            ui.add_space(40.0);
        });
    }

    fn logout(&mut self) {
        self.store.update(|d| d.session = None);
        self.player.send(crate::player::PlayerCmd::ClearQueue);
        self.logged_in = false;
        self.api = None;
        self.mode_demo = false;
        self.songs.clear();
        self.albums.clear();
        self.artists.clear();
        self.library_loaded = false;
        self.detail_data.clear();
        self.detail_stack.clear();
        self.screen = crate::Screen::Home;
    }
}

fn section_card(ui: &mut egui::Ui, w: f32, pal: &Palette, title: &str, content: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(pal.bg_panel)
        .stroke(egui::Stroke::new(1.0, pal.border))
        .corner_radius(egui::CornerRadius::same(14))
        .inner_margin(egui::Margin::symmetric(18, 14))
        .show(ui, |ui| {
            ui.set_width(w - 36.0);
            ui.label(egui::RichText::new(title).size(15.0).color(pal.fg).strong());
            ui.add_space(8.0);
            content(ui);
        });
}

pub fn open_url(url: &str) {
    #[cfg(target_os = "windows")]
    std::process::Command::new("cmd").args(["/C", "start", "", url]).spawn().ok();
    #[cfg(target_os = "macos")]
    std::process::Command::new("open").arg(url).spawn().ok();
    #[cfg(all(unix, not(target_os = "macos")))]
    std::process::Command::new("xdg-open").arg(url).spawn().ok();
}

pub fn _u(_: Vec2, _: &dyn Fn() -> widgets::SongRowCtx<'static>) {}
