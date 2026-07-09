use eframe::egui;

use crate::EONE;

#[derive(Default)]
pub struct NewProjectForm {
    name: String,
    konum: String,
}

impl EONE {
    pub fn proj_ui(&mut self, ui: &mut egui::Ui) {
        egui::Panel::right("new_proj_panel")
            .resizable(true)
            .show(ui, |ui| {
                ui.heading("Yeni Proje");
                ui.label("Isim");
                ui.text_edit_singleline(&mut self.menu.n_proj.name);
                ui.label("Konum");
                ui.text_edit_singleline(&mut self.menu.n_proj.konum);
                ui.separator();
                if ui.button("Proje ekle").clicked() {
                    let name = std::mem::take(&mut self.menu.n_proj.name);
                    let pos = std::mem::take(&mut self.menu.n_proj.konum);
                    let _ = self.add_project(name, pos);
                }
            });

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("projeler");
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Grid::new("proj_grid")
                        .num_columns(3)
                        .striped(true)
                        .show(ui, |ui| {
                            ui.strong("ID");
                            ui.strong("ISIM");
                            ui.strong("KONUM");
                            ui.end_row();
                            for p in self.proj_m.projects() {
                                ui.label(format!("{}", p.id().0));
                                ui.label(p.name());
                                ui.label(p.pos());
                                ui.end_row();
                            }
                        });
                });
        });
    }
}
