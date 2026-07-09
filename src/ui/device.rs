use eframe::egui::{self, ViewportBuilder, ViewportId};

use crate::{
    EONE,
    app::{BrandID, DeviceEvent, DeviceId, DeviceStatus, DeviceType, ModelId, ProjId},
};

#[derive(Default)]
pub struct NewDeviceForm {
    brand: BrandID,
    model: ModelId,
    proj: ProjId,
    serial: String,
    asset_no: String,
    ty: DeviceType,
    status: DeviceStatus,
}

#[derive(Default)]
pub struct DeviceInfo {
    pub target: Option<DeviceId>,
    form: DeviceUpdateForm,
}

impl EONE {
    pub fn device_ui(&mut self, ui: &mut egui::Ui) {
        egui::Panel::right("new_menu_panel")
            .resizable(true)
            .show(ui, |ui| {
                if self.brand_m.is_empty() {
                    ui.strong("Lutfen once marka ekle!");
                    return;
                }
                ui.heading("Yeni makina");
                ui.label("Marka");
                egui::ComboBox::from_id_salt("brands")
                    .selected_text(
                        self.brand_m
                            .get_brand(self.menu.n_dev.brand)
                            .map(|p| p.name())
                            .unwrap_or_else(|| "Marka Sec"),
                    )
                    .show_ui(ui, |ui| {
                        for b in self.brand_m.brands() {
                            ui.selectable_value(
                                &mut self.menu.n_dev.brand,
                                b.id(),
                                b.name().to_string(),
                            );
                        }
                    });
                ui.label("Model");
                egui::ComboBox::from_id_salt("models")
                    .selected_text(
                        self.brand_m
                            .get_brand(self.menu.n_dev.brand)
                            .and_then(|band| {
                                band.models().find(|m| m.id() == self.menu.n_dev.model)
                            })
                            .map(|m| m.name())
                            .unwrap_or_else(|| "Model Sec"),
                    )
                    .show_ui(ui, |ui| {
                        let Some(brand) = self.brand_m.get_brand(self.menu.n_dev.brand) else {
                            return;
                        };

                        for m in brand.models() {
                            ui.selectable_value(
                                &mut self.menu.n_dev.model,
                                m.id(),
                                m.name().to_string(),
                            );
                        }
                    });

                ui.label("Serial");
                ui.text_edit_singleline(&mut self.menu.n_dev.serial);
                ui.label("Asset No");
                ui.text_edit_singleline(&mut self.menu.n_dev.asset_no);
                ui.label("Durum");
                egui::ComboBox::from_id_salt("satatus")
                    .selected_text(format!("{}", self.menu.n_dev.status))
                    .show_ui(ui, |ui| {
                        use DeviceStatus::*;
                        for t in [Active, Deactive, Broken, Service, Rental] {
                            ui.selectable_value(&mut self.menu.n_dev.status, t, format!("{}", t));
                        }
                    });

                ui.label("Tip");
                egui::ComboBox::from_id_salt("ty")
                    .selected_text(format!("{}", self.menu.n_dev.ty))
                    .show_ui(ui, |ui| {
                        use DeviceType::*;
                        for t in [GPS, TotalStation, HandUnit, Nivo] {
                            ui.selectable_value(&mut self.menu.n_dev.ty, t, format!("{}", t));
                        }
                    });
                ui.label("Proje");
                egui::ComboBox::from_id_salt("proj")
                    .selected_text(
                        self.proj_m
                            .get_project(self.menu.n_dev.proj)
                            .map(|p| p.name())
                            .unwrap_or_else(|| "Proje Sec")
                            .to_string(),
                    )
                    .show_ui(ui, |ui| {
                        for p in self.proj_m.projects() {
                            ui.selectable_value(
                                &mut self.menu.n_dev.proj,
                                p.id(),
                                format!("{} - {}", p.pos(), p.name()),
                            );
                        }
                    });
                ui.separator();
                if ui.button("Ekle").clicked() {
                    let serial = std::mem::take(&mut self.menu.n_dev.serial);
                    let asset_no = std::mem::take(&mut self.menu.n_dev.asset_no);
                    let _ = self.add_device(
                        self.menu.n_dev.ty,
                        self.menu.n_dev.brand,
                        self.menu.n_dev.model,
                        self.menu.n_dev.proj,
                        serial,
                        asset_no,
                        self.menu.n_dev.status,
                    );
                }
            });

        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Grid::new("devices").num_columns(7).show(ui, |ui| {
                        ui.strong("Il");
                        ui.strong("Proje");
                        ui.strong("Tip");
                        ui.strong("Marka");
                        ui.strong("Model");
                        ui.strong("Seri");
                        ui.strong("Durum");
                        ui.end_row();
                        for d in self.device_m.devices() {
                            let brand = self.brand_m.get_brand(d.brand()).unwrap();
                            let model = brand.get_model(d.model()).unwrap();
                            let proj = self.proj_m.get_project(d.project()).unwrap();
                            ui.label(proj.pos().to_string());
                            ui.label(proj.name().to_string());
                            ui.label(format!("{}", d.ty));
                            ui.label(brand.name());
                            ui.label(model.name());
                            ui.label(&d.serial);
                            ui.label(format!("{}", d.status()));
                            if ui.button("Detay").clicked() {
                                self.menu.i_dev.target = Some(d.id());
                            }
                            ui.end_row()
                        }
                    });
                });
        });
    }
}

#[derive(Default)]
struct DeviceUpdateForm {
    new_stat: DeviceStatus,
    new_project: ProjId,
}

impl EONE {
    pub fn device_info(&mut self, ui: &egui::Context) {
        let Some(dev_id) = self.menu.i_dev.target else {
            return;
        };

        let mut new_events: Vec<DeviceEvent> = Vec::new();
        let mut new_project: Option<ProjId> = None;

        let Some(dev) = ({ self.device_m.get_device_mut(dev_id) }) else {
            return;
        };

        ui.show_viewport_immediate(
            ViewportId::from_hash_of("dev_info"),
            ViewportBuilder::default()
                .with_decorations(false)
                .with_title(&dev.asset_no),
            |ui, _| {
                egui::Panel::top("title_bar").show(ui, |ui| {
                    let title_bar_rect = ui.max_rect();
                    let title_bar_res = ui.interact(
                        title_bar_rect,
                        ui.id().with("title_bad_drag"),
                        egui::Sense::click_and_drag(),
                    );
                    if ui.button("Exit").clicked() {
                        self.menu.i_dev.target = None;
                    }
                    if title_bar_res.drag_started() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                });

                egui::CentralPanel::default().show(ui, |ui| {
                    let brand = self.brand_m.get_brand(dev.brand()).unwrap();
                    let model = brand.get_model(dev.model()).unwrap();
                    let proj = self.proj_m.get_project(dev.project()).unwrap();
                    ui.heading(format!("{} - {}", dev.id().0, &dev.serial));
                    egui::Grid::new("devices").num_columns(7).show(ui, |ui| {
                        ui.strong("Il");
                        ui.strong("Proje");
                        ui.strong("Tip");
                        ui.strong("Marka");
                        ui.strong("Model");
                        ui.strong("Seri");
                        ui.strong("Durum");
                        ui.end_row();
                        ui.label(proj.pos().to_string());
                        ui.label(proj.name().to_string());
                        ui.label(format!("{}", dev.ty));
                        ui.label(brand.name());
                        ui.label(model.name());
                        ui.label(&dev.serial);
                        ui.label(format!("{}", dev.status()));
                        ui.end_row();
                    });
                    ui.separator();

                    ui.label("Durum");
                    egui::ComboBox::from_id_salt("satatus")
                        .selected_text(format!("{}", self.menu.i_dev.form.new_stat))
                        .show_ui(ui, |ui| {
                            use DeviceStatus::*;
                            for t in [Active, Deactive, Broken, Service, Rental] {
                                ui.selectable_value(
                                    &mut self.menu.i_dev.form.new_stat,
                                    t,
                                    format!("{}", t),
                                );
                            }
                        });
                    ui.end_row();
                    ui.label("Proje");
                    egui::ComboBox::from_id_salt("proj")
                        .selected_text(
                            self.proj_m
                                .get_project(self.menu.i_dev.form.new_project)
                                .map(|p| p.name())
                                .unwrap_or_else(|| "Proje Sec")
                                .to_string(),
                        )
                        .show_ui(ui, |ui| {
                            for p in self.proj_m.projects() {
                                ui.selectable_value(
                                    &mut self.menu.i_dev.form.new_project,
                                    p.id(),
                                    format!("{} - {}", p.pos(), p.name()),
                                );
                            }
                        });
                    ui.end_row();
                    if ui.button("Kaydet").clicked() {
                        if dev.status() != self.menu.i_dev.form.new_stat {
                            dev.change_status(self.menu.i_dev.form.new_stat);
                            new_events.push(dev.history.last().unwrap().clone());
                        }
                        if dev.project() != self.menu.i_dev.form.new_project {
                            println!("PROJECT CHANGED BUT UI");
                            let proj = self.proj_m.get_project(dev.project()).unwrap();
                            let new_proj = self
                                .proj_m
                                .get_project(self.menu.i_dev.form.new_project)
                                .unwrap();
                            let target_proj = self.menu.i_dev.form.new_project;
                            dev.change_project(
                                self.menu.i_dev.form.new_project,
                                format!("{} - {}", proj.pos(), proj.name()),
                                format!("{} - {}", new_proj.pos(), new_proj.name()),
                            );
                            new_events.push(dev.history.last().unwrap().clone());
                            new_project = Some(target_proj);
                        }
                    }
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .stick_to_bottom(true)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for h in &dev.history {
                                ui.label(format!("{}", h));
                                ui.end_row();
                            }
                        });
                });
            },
        );

        for ev in &new_events { if let Err(e) = self.insert_device_event(dev_id, ev) { 
            eprintln!("Failed to persist device even: {e}");
        }}

        if let Some(new_proj) = new_project {
            if let Err(e) = self.db.execute("update devices set project id = ? where id = ?", (new_proj.0, dev_id.0)) {
            eprintln!("Failed to update device project_id: {e}");

            }
        }
    }
}
