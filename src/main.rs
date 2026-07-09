use eframe::egui;

use crate::{
    app::{BrandManager, DeviceManager, OrgManager, ProjManager},
    ui::EONEUi,
};

pub mod app;
pub mod db;
pub mod ui;

pub struct EONE {
    brand_m: BrandManager,
    device_m: DeviceManager,
    org_m: OrgManager,
    proj_m: ProjManager,
    menu: EONEUi,
    db: rusqlite::Connection,
}

fn main() -> eframe::Result<()> {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("EONE")
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).unwrap(),
            ),
        ..Default::default()
    };
    eframe::run_native(
        "EONE",
        opts,
        Box::new(|cc| Ok(Box::new(EONE::new(cc).load_all()))),
    )
}

impl EONE {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let path = dirs::home_dir().expect("No home dir?").join("eone.db");
        let db = crate::db::open_db(&path).expect("Failed to open eone.db");
        Self {
            brand_m: BrandManager::default(),
            device_m: DeviceManager::default(),
            org_m: OrgManager::default(),
            proj_m: ProjManager::default(),
            menu: EONEUi::default(),
            db,
        }
    }

    fn load_all(mut self) -> Self {
        println!("Loading!");
        let _ = self.load_brands();
        println!("load_bands!");
        let _ = self.load_models();
        println!("load_models!");
        let _ = self.load_project();
        println!("load_proj!");
        let _ = self.load_device();
        println!("load_device!");
        let _ = self.load_history();
        println!("load_history!");
        self
    }

}
