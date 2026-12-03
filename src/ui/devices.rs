use eframe::egui::{self, Ui};

use crate::{
    app::App,
    backend::{DeviceSummary, Transport},
};

pub fn picker(app: &mut App, ui: &mut Ui) {
    let selected_text = app
        .selected
        .as_ref()
        .and_then(|key| app.devices.iter().find(|device| &device.key == key))
        .map_or_else(|| "未选择设备".into(), label);

    let mut pick = None;
    let mut pair = None;

    egui::ComboBox::from_id_salt("devices")
        .selected_text(selected_text)
        .width(280.0)
        .show_ui(ui, |ui| {
            if app.devices.is_empty() && app.apple_tvs.is_empty() {
                ui.label("未找到设备");
            }
            for device in &app.devices {
                if ui
                    .selectable_label(app.selected.as_ref() == Some(&device.key), label(device))
                    .clicked()
                {
                    pick = Some(device.key.clone());
                }
            }
            for device in &app.apple_tvs {
                if ui
                    .selectable_label(false, format!("{} · 可配对", device.name))
                    .clicked()
                {
                    pair = Some(device.clone());
                }
            }
        });

    if let Some(device) = pair {
        app.pair_apple_tv(device);
    } else if let Some(key) = pick {
        app.select(key);
    }
    if ui.button("通过 Wi-Fi 配对").clicked() {
        app.start_wireless_pairing();
    }
}

fn label(device: &DeviceSummary) -> String {
    let transport = match device.transport {
        Transport::Usb => "USB",
        Transport::Network => "Wi-Fi",
        Transport::Remote => "通过 Wi-Fi 配对",
    };
    format!("{} · {transport}", device.name)
}
