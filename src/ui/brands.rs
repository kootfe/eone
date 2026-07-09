use eframe::egui::{self, ViewportBuilder, ViewportId};

use crate::{EONE, app::BrandID};

#[derive(Default)]
pub struct NewBrandForm {
    name: String,
}

impl EONE {
    pub fn brands_ui(&mut self, ui: &mut egui::Ui) {
        egui::Panel::right("new_brand_panel")
            .resizable(true)
            .show(ui, |ui| {
                ui.heading("Yeni Marka");
                ui.label("Isim");
                ui.text_edit_singleline(&mut self.menu.n_bran.name);
                ui.separator();
                if ui.button("Marka ekle").clicked() {
                    let name = std::mem::take(&mut self.menu.n_bran.name);
                    let _ = self.add_brand(name); //advanced error handleing. ToDo: add ?
                }
            });

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Markalar");
            egui::Grid::new("brand_grid")
                .num_columns(3)
                .striped(true)
                .show(ui, |ui| {
                    ui.strong("ID");
                    ui.strong("ISIM");
                    ui.strong("Detay");
                    ui.end_row();
                    for b in self.brand_m.brands() {
                        ui.label(format!("{}", b.id().0));
                        ui.label(b.name());
                        if ui.button("Yonet").clicked() {
                            self.menu.i_bran.target = Some(b.id())
                        }
                        ui.end_row();
                    }
                });
        });
    }
}

#[derive(Default)]
pub struct BrandInfo {
    pub target: Option<BrandID>,
    pub tab: BrandInfoTab,
    pub form: NewModelForm,
}

#[derive(Default)]
pub struct NewModelForm {
    name: String,
}

#[derive(Default, PartialEq)]
pub enum BrandInfoTab {
    #[default]
    Info,
    NewModel,
}

impl EONE {
    pub fn brand_info(&mut self, ui: &egui::Context) {
        let Some(_brand_id) = self.menu.i_bran.target else {
            return;
        };

        let (brand_name, models): (String, Vec<(u32, String)>) = {
            let Some(brand) = self.brand_m.get_brand(_brand_id) else {
                return;
            };
            let brand_name = brand.name().to_string();
            let models = brand
                .models()
                .map(|m| (m.id().0, m.name().to_string()))
                .collect();
            (brand_name, models)
        };

        ui.show_viewport_immediate(
            ViewportId::from_hash_of("brand_info"),
            ViewportBuilder::default()
                .with_decorations(false)
                .with_title(brand_name.clone()),
            |ui, _| {
                egui::Panel::top("title_bar").show(ui, |ui| {
                    let title_bar_rect = ui.max_rect();
                    let title_bar_res = ui.interact(
                        title_bar_rect,
                        ui.id().with("title_bad_drag"),
                        egui::Sense::click_and_drag(),
                    );
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.menu.i_bran.tab, BrandInfoTab::Info, "Bilgi");
                        ui.selectable_value(
                            &mut self.menu.i_bran.tab,
                            BrandInfoTab::NewModel,
                            "Yeni Model",
                        );
                        if ui.button("Exit").clicked() {
                            self.menu.i_bran.target = None;
                        }
                    });
                    if title_bar_res.drag_started() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                });
                egui::CentralPanel::default().show(ui, |ui| match self.menu.i_bran.tab {
                    BrandInfoTab::Info => Self::brand_info_main(ui, &brand_name, &models),
                    BrandInfoTab::NewModel => {
                        ui.label("Isim:");
                        ui.text_edit_singleline(&mut self.menu.i_bran.form.name);
                        if ui.button("Ekle").clicked() {
                            let name = std::mem::take(&mut self.menu.i_bran.form.name);
                            let _ = self.add_model(_brand_id, name);
                        }
                    }
                });
            },
        );
    }

    fn brand_info_main(ui: &mut egui::Ui, brand_name: &str, models: &[(u32, String)]) {
        ui.heading(brand_name.to_string());
        ui.label("Model listesi:");
        ui.end_row();
        if models.is_empty() {
            ui.label("There is none :(");
        } else {
            egui::Grid::new("models_list")
                .num_columns(2)
                .show(ui, |ui| {
                    ui.strong("ID");
                    ui.strong("ISIM");
                    ui.end_row();
                    for (id, name) in models {
                        ui.label(format!("{}", id));
                        ui.label(name);
                        ui.end_row();
                    }
                });
        }
    }
}
