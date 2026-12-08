use crate::icons::{self, Icon};
use crate::theme::Palette;
use crate::App;
use egui::{Color32, Pos2, Rect, Vec2};

pub struct LoginForm {
    pub server: String,
    pub port: String,
    pub login: String,
    pub password: String,
    pub otp: String,
    pub https: bool,
    pub trust_all: bool,
}

impl Default for LoginForm {
    fn default() -> Self {
        LoginForm {
            server: String::new(),
            port: String::new(),
            login: String::new(),
            password: String::new(),
            otp: String::new(),
            https: false,
            trust_all: false,
        }
    }
}

thread_local! {
    static FORM: std::cell::RefCell<LoginForm> = std::cell::RefCell::new(LoginForm::default());
}

impl App {
    pub fn login_screen(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        // фоновые декоративные круги
        let rect = ui.max_rect();
        let t = self.shimmer_t;
        for i in 0..3 {
            let cx = rect.min.x + rect.width() * (0.15 + 0.35 * i as f32) + (t * 0.3 + i as f32).sin() * 30.0;
            let cy = rect.min.y + rect.height() * (0.2 + 0.3 * i as f32) + (t * 0.23 + i as f32 * 2.0).cos() * 40.0;
            let r = 140.0 + i as f32 * 60.0;
            ui.painter().circle_filled(
                Pos2::new(cx, cy),
                r,
                pal.accent.gamma_multiply(0.05 + 0.02 * i as f32),
            );
        }

        egui::Frame::new().show(ui, |ui| {
            ui.centered_and_justified(|ui| {
                ui.vertical_centered(|ui| {
                    let card_w = 420.0f32;
                    ui.set_max_width(card_w);

                    // логотип
                    let logo_rect = Rect::from_center_size(ui.cursor().center_top() + Vec2::new(0.0, 40.0), Vec2::splat(72.0));
                    ui.allocate_rect(Rect::from_center_size(logo_rect.center(), Vec2::splat(80.0)), egui::Sense::hover());
                    ui.painter().circle_filled(logo_rect.center(), 36.0, pal.accent);
                    icons::draw(ui.painter(), Icon::Note, logo_rect, Color32::WHITE, 3.0);
                    ui.add_space(16.0);
                    ui.label(egui::RichText::new("Sonora").size(30.0).color(pal.fg).strong());
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new("Музыка с вашего Synology NAS").size(13.5).color(pal.fg_dim));
                    ui.add_space(28.0);

                    egui::Frame::new()
                        .fill(pal.bg_panel)
                        .stroke(egui::Stroke::new(1.0, pal.border))
                        .corner_radius(egui::CornerRadius::same(18))
                        .inner_margin(egui::Margin::same(24))
                        .show(ui, |ui| {
                            ui.set_width(card_w - 48.0);
                            FORM.with(|f| {
                                let mut form = f.borrow_mut();
                                ui.label(egui::RichText::new("Адрес NAS").size(12.5).color(pal.fg_dim));
                                ui.add_space(2.0);
                                ui.horizontal(|ui| {
                                    let w1 = ui.available_width() - 90.0;
                                    ui.add_sized([w1, 36.0], egui::TextEdit::singleline(&mut form.server).hint_text("192.168.1.10 или nas.home").desired_width(w1));
                                    ui.add_sized([80.0, 36.0], egui::TextEdit::singleline(&mut form.port).hint_text("5000"));
                                });
                                ui.add_space(10.0);
                                ui.label(egui::RichText::new("Логин").size(12.5).color(pal.fg_dim));
                                ui.add_space(2.0);
                                ui.add_sized([ui.available_width(), 36.0], egui::TextEdit::singleline(&mut form.login));
                                ui.add_space(10.0);
                                ui.label(egui::RichText::new("Пароль").size(12.5).color(pal.fg_dim));
                                ui.add_space(2.0);
                                let pass = egui::TextEdit::singleline(&mut form.password).password(true);
                                let pass_resp = ui.add_sized([ui.available_width(), 36.0], pass);
                                ui.add_space(10.0);
                                ui.label(egui::RichText::new("Код двухфакторной защиты (если включена)").size(11.5).color(pal.fg_faint));
                                ui.add_space(2.0);
                                ui.add_sized([160.0, 34.0], egui::TextEdit::singleline(&mut form.otp).hint_text("123456"));
                                ui.add_space(12.0);
                                ui.horizontal(|ui| {
                                    ui.checkbox(&mut form.https, egui::RichText::new("HTTPS").color(pal.fg_dim).size(13.0));
                                    ui.add_space(12.0);
                                    ui.checkbox(&mut form.trust_all, egui::RichText::new("Доверять самоподписанным сертификатам").color(pal.fg_dim).size(13.0));
                                });
                                ui.add_space(18.0);

                                if !self.login_error.is_empty() {
                                    ui.label(egui::RichText::new(&self.login_error).size(12.5).color(pal.danger));
                                    ui.add_space(10.0);
                                }

                                let label = if self.login_busy { "Подключение…" } else { "Подключиться к NAS" };
                                let clicked = crate::widgets::primary_button(ui, label, pal, !self.login_busy).clicked()
                                    || (pass_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                                if clicked && !self.login_busy {
                                    let (srv, port, lg, pw, otp, https, trust) = (
                                        form.server.clone(),
                                        form.port.clone(),
                                        form.login.clone(),
                                        form.password.clone(),
                                        form.otp.clone(),
                                        form.https,
                                        form.trust_all,
                                    );
                                    self.login_nas(&srv, &port, https, trust, &lg, &pw, &otp);
                                }
                                ui.add_space(14.0);
                                ui.separator();
                                ui.add_space(10.0);
                                ui.vertical_centered(|ui| {
                                    let demo = ui.add(egui::Button::new(egui::RichText::new("Попробовать демо-режим").size(13.5).color(pal.accent)).frame(false));
                                    if demo.clicked() {
                                        self.enter_demo();
                                    }
                                    ui.add_space(4.0);
                                    ui.label(egui::RichText::new("Открытая музыка Creative Commons, без NAS").size(11.0).color(pal.fg_faint));
                                });
                            });
                        });
                });
            });
        });
    }
}
