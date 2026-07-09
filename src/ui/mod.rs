pub mod brands;
pub mod device;
pub mod org;
pub mod project;

use eframe::egui;

use crate::{
    EONE,
    ui::{
        brands::{BrandInfo, NewBrandForm},
        device::{DeviceInfo, NewDeviceForm},
        org::NewOrgForm,
        project::NewProjectForm,
    },
};

#[derive(Default)]
pub struct EONEUi {
    m_tab: MainTab,
    n_bran: NewBrandForm,
    i_bran: BrandInfo,
    n_dev: NewDeviceForm,
    i_dev: DeviceInfo,
    n_org: NewOrgForm,
    n_proj: NewProjectForm,
}

#[derive(Default, PartialEq)]
pub enum MainTab {
    #[default]
    Devices,
    Brands,
    Orgs,
    Projects,
}

impl eframe::App for EONE {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("selection").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.menu.m_tab, MainTab::Devices, "Makinalar");
                ui.selectable_value(&mut self.menu.m_tab, MainTab::Brands, "Markalar");
                ui.selectable_value(&mut self.menu.m_tab, MainTab::Orgs, "Organizasyonlar");
                ui.selectable_value(&mut self.menu.m_tab, MainTab::Projects, "Projeler");
            });
        });
        match self.menu.m_tab {
            MainTab::Brands => self.brands_ui(ui),
            MainTab::Devices => self.device_ui(ui),
            MainTab::Orgs => self.orgs_ui(ui),
            MainTab::Projects => self.proj_ui(ui),
        }
        self.brand_info(ui);
        self.device_info(ui);
    }
}
