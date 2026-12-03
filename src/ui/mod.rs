mod device_page;
mod devices;
mod widgets;

pub use device_page::device_page;

use eframe::egui::{self, FontFamily, RichText};

use crate::app::{App, Wireless};

pub fn setup(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    // 中文字库：egui 自带字体不含 CJK 字形，中文会显示为方框。
    // 内嵌 Noto Sans CJK SC 子集（仅含本程序用到的字符），让中文正常显示。
    fonts.font_data.insert(
        "NotoSansCJKsc".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../../assets/NotoSansCJKsc-subset.otf"
        ))),
    );
    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    proportional.retain(|name| name != "Hack");
    proportional.insert(0, "NotoSansCJKsc".to_owned());
    proportional.insert(1.min(proportional.len()), "Hack".to_owned());
    // 日志用等宽字体：Hack 优先，中文回退到 CJK 字库。
    let monospace = fonts.families.entry(FontFamily::Monospace).or_default();
    monospace.push("NotoSansCJKsc".to_owned());
    ctx.set_fonts(fonts);

    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
    });
}

pub fn top_bar(app: &mut App, ui: &mut egui::Ui) {
    egui::Panel::top("top_bar").show(ui, |ui| {
        ui.add_space(5.0);
        ui.horizontal(|ui| {
            devices::picker(app, ui);

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.toggle_value(&mut app.show_logs, "日志");
            });
        });
        ui.add_space(5.0);
    });
}

pub fn logs(app: &mut App, ui: &mut egui::Ui) {
    egui::Panel::bottom("logs")
        .resizable(true)
        .default_size(180.0)
        .show_collapsible(ui, &mut app.show_logs, |ui| {
            egui::ScrollArea::vertical()
                .stick_to_bottom(true)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    app.logs.read(|lines| {
                        for line in lines {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing.x = 5.0;
                                ui.label(
                                    RichText::new(line.level.as_str())
                                        .monospace()
                                        .color(level_color(ui, line.level)),
                                );
                                ui.label(RichText::new(&line.target).monospace().weak());
                                ui.label(RichText::new(&line.message).monospace());
                            });
                        }
                    });
                });
        });
}

pub fn wireless_modal(app: &mut App, ctx: &egui::Context) {
    let Some(state) = &mut app.wireless else {
        return;
    };

    let mut close = false;
    let mut submitted_pin = None;
    egui::Modal::new(egui::Id::new("wireless")).show(ctx, |ui| {
        ui.set_width(360.0);
        ui.heading("通过 Wi-Fi 配对");
        match state {
            Wireless::Advertising(host) => {
                widgets::label(
                    ui,
                    "无线配对仅支持 iOS 27 及更高版本。请在设备上前往「设置 → 隐私与安全性 → 开发者模式」。",
                );
                ui.add_space(10.0);
                ui.label(format!("这台电脑正以“{host}”发起配对。"));
                widgets::label(ui, "请在设备上选择它以开始配对。");
                ui.add_space(6.0);
                widgets::spinner(ui);
            }
            Wireless::ConnectingAppleTv(name) => {
                ui.label(format!("正在连接“{name}”……"));
                ui.add_space(6.0);
                widgets::spinner(ui);
            }
            Wireless::Connected => {
                ui.label("设备已连接，正在等待验证码……");
                ui.add_space(6.0);
                widgets::spinner(ui);
            }
            Wireless::EnterPin { host, pin } => {
                ui.label(format!("这台电脑正以“{host}”进行配对。"));
                ui.add_space(6.0);
                ui.label("请输入 Apple TV 上显示的验证码：");
                ui.add_space(6.0);
                ui.add(
                    egui::TextEdit::singleline(pin)
                        .char_limit(6)
                        .desired_width(120.0),
                );
                pin.retain(|character| character.is_ascii_digit());
                let valid = pin.len() == 6;
                let enter = valid && ui.input(|input| input.key_pressed(egui::Key::Enter));
                let clicked = ui.add_enabled(valid, egui::Button::new("配对")).clicked();
                if enter || clicked {
                    submitted_pin = Some(pin.clone());
                }
            }
            Wireless::PairingAppleTv => {
                ui.label("正在与 Apple TV 配对……");
                ui.add_space(6.0);
                widgets::spinner(ui);
            }
            Wireless::Pin(pin) => {
                ui.label("请在设备上输入以下验证码：");
                ui.add_space(6.0);
                ui.label(RichText::new(pin.as_str()).monospace().size(30.0).strong());
            }
            Wireless::Failed(message) => widgets::error(ui, message),
        }

        ui.add_space(14.0);
        let button = if matches!(state, Wireless::Failed(_)) {
            "关闭"
        } else {
            "取消"
        };
        if ui.button(button).clicked() {
            close = true;
        }
    });

    if let Some(pin) = submitted_pin {
        app.submit_wireless_pin(pin);
    } else if close {
        app.stop_wireless_pairing();
    }
}

fn level_color(ui: &egui::Ui, level: tracing::Level) -> egui::Color32 {
    match level {
        tracing::Level::ERROR => ui.visuals().error_fg_color,
        tracing::Level::WARN => ui.visuals().warn_fg_color,
        _ => ui.visuals().weak_text_color(),
    }
}
