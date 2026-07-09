use eframe::egui;

use crate::EONE;

#[derive(Default)]
pub struct NewOrgForm {
    name: String,
}

impl EONE {
    pub fn orgs_ui(&mut self, ui: &mut egui::Ui) {
        egui::Panel::right("new_brand_panel")
            .resizable(true)
            .show(ui, |ui| {
                ui.heading("Yeni Organizasyon");
                ui.label("Isim");
                ui.text_edit_singleline(&mut self.menu.n_org.name);
                ui.separator();
                if ui.button("Organizasyon ekle").clicked() {
                    self.org_m
                        .add_org(std::mem::take(&mut self.menu.n_org.name));
                }
            });

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Organizasyonlar");
            egui::Grid::new("brand_grid")
                .num_columns(2)
                .striped(true)
                .show(ui, |ui| {
                    ui.strong("ID");
                    ui.strong("ISIM");
                    ui.end_row();
                    for o in self.org_m.orgs() {
                        ui.label(format!("{}", o.id().0));
                        ui.label(o.name());
                        ui.end_row();
                    }
                });
        });
    }
}
