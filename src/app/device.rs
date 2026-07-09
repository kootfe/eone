use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

use chrono::Local;

use crate::EONE;
use crate::app::BrandID;
use crate::app::ModelId;
use crate::app::ProjId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct DeviceId(pub u32);

#[derive(Default)]
pub struct DeviceManager {
    devices: HashMap<DeviceId, Device>,
    next_id: DeviceId,
}

impl DeviceManager {
    pub fn get_device(&self, id: DeviceId) -> Option<&Device> {
        self.devices.get(&id)
    }

    pub fn get_device_mut(&mut self, id: DeviceId) -> Option<&mut Device> {
        self.devices.get_mut(&id)
    }

    pub fn add_device(
        &mut self,
        ty: DeviceType,
        brand: BrandID,
        model: ModelId,
        project: ProjId,
        serial: impl Into<String>,
        asset_no: impl Into<String>,
        status: DeviceStatus,
    ) -> DeviceId {
        let id = self.next_id;
        let b = Device::new(id, brand, model, project, serial, asset_no, ty, status);
        self.add_device_internal(b);
        self.next_id.0 += 1;
        id
    }

    fn add_device_internal(&mut self, b: Device) {
        self.devices.insert(b.id, b);
    }

    pub fn devices(&self) -> impl Iterator<Item = &Device> {
        self.devices.values()
    }
}

pub struct Device {
    id: DeviceId,
    pub ty: DeviceType,
    brand: BrandID,
    model: ModelId,
    project: ProjId,
    pub serial: String,
    pub asset_no: String,
    pub history: Vec<DeviceEvent>,
}

impl Device {
    pub fn raw(
        id: DeviceId,
        brand: BrandID,
        model: ModelId,
        project: ProjId,
        serial: impl Into<String>,
        asset_no: impl Into<String>,
        ty: DeviceType,
        _status: DeviceStatus,
    ) -> Self {
        Self {
            id,
            brand,
            model,
            ty,
            project,
            serial: serial.into(),
            asset_no: asset_no.into(),
            history: Vec::new(),
        }
    }
    pub fn new(
        id: DeviceId,
        brand: BrandID,
        model: ModelId,
        project: ProjId,
        serial: impl Into<String>,
        asset_no: impl Into<String>,
        ty: DeviceType,
        status: DeviceStatus,
    ) -> Self {
        let mut sf = Self::raw(id, brand, model, project, serial, asset_no, ty, status);
        sf.history.push(DeviceEvent {
            time: Local::now(),
            kind: DeviceEventKind::Created,
        });
        sf.history.push(DeviceEvent {
            time: Local::now(),
            kind: DeviceEventKind::StatusChanged {
                from: DeviceStatus::Active,
                to: status,
            },
        });
        sf
    }

    pub fn id(&self) -> DeviceId {
        self.id
    }
    pub fn brand(&self) -> BrandID {
        self.brand
    }
    pub fn model(&self) -> ModelId {
        self.model
    }
    pub fn project(&self) -> ProjId {
        self.project
    }

    pub fn change_status(&mut self, to: DeviceStatus) {
        let from = self.status();
        self.history.push(DeviceEvent {
            time: Local::now(),
            kind: DeviceEventKind::StatusChanged { from, to },
        });
    }

    pub fn status(&self) -> DeviceStatus {
        for e in self.history.iter().rev() {
            match e.kind {
                DeviceEventKind::StatusChanged { to, .. } => return to,
                _ => continue,
            }
        }
        panic!("UNREACHABLE!");
    }

    pub fn change_project(
        &mut self,
        to: ProjId,
        from_label: impl Into<String>,
        to_label: impl Into<String>,
    ) {
        println!("PROJECT CHANGED");
        self.history.push(DeviceEvent {
            time: Local::now(),
            kind: DeviceEventKind::ProjectChanged {
                from: from_label.into(),
                to: to_label.into(),
            },
        });
        self.project = to;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum DeviceType {
    #[default]
    GPS,
    TotalStation,
    HandUnit,
    Nivo,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum DeviceStatus {
    #[default]
    Active,
    Deactive,
    Rental,
    Service,
    Broken,
}

impl std::fmt::Display for DeviceStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use DeviceStatus::*;
        match self {
            Active => write!(f, "Aktif"),
            Deactive => write!(f, "Depoda"),
            Broken => write!(f, "Bozuk"),
            Rental => write!(f, "Kiralik"),
            Service => write!(f, "Servis"),
        }
    }
}

impl std::fmt::Display for DeviceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use DeviceType::*;
        match self {
            GPS => write!(f, "GPS"),
            TotalStation => write!(f, "Total Station"),
            HandUnit => write!(f, "Hand Unit"),
            Nivo => write!(f, "Nivo"),
        }
    }
}

impl FromStr for DeviceType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use DeviceType::*;

        match s {
            "GPS" => Ok(GPS),
            "Total Station" => Ok(TotalStation),
            "Hand Unit" => Ok(HandUnit),
            "Nivo" => Ok(Nivo),
            _ => Err(()),
        }
    }
}

impl FromStr for DeviceStatus {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use DeviceStatus::*;

        match s {
            "Aktif" => Ok(Active),
            "Depoda" => Ok(Deactive),
            "Kiralik" => Ok(Rental),
            "Servis" => Ok(Service),
            "Bozuk" => Ok(Broken),
            _ => Err(()),
        }
    }
}

#[derive(Clone)]
pub struct DeviceEvent {
    pub time: chrono::DateTime<chrono::Local>,
    pub kind: DeviceEventKind,
}

#[derive(Clone)]
pub enum DeviceEventKind {
    Created,
    Returned,
    StatusChanged {
        from: DeviceStatus,
        to: DeviceStatus,
    },
    ProjectChanged {
        from: String,
        to: String,
    },
}

impl std::fmt::Display for DeviceEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let t = format!("{}", self.time);
        match &self.kind {
            DeviceEventKind::Created => write!(f, "Device created at {}", t),
            DeviceEventKind::Returned => write!(f, "Device returned from project at {}", t),
            DeviceEventKind::StatusChanged { from, to } => {
                write!(f, "Status changed from {} to {} at {}", from, to, t)
            }
            DeviceEventKind::ProjectChanged { from, to } => {
                write!(f, "Project changed from {} to {} at {}", from, to, t)
            }
        }
    }
}

impl EONE {
    pub fn load_device(&mut self) -> rusqlite::Result<()> {
        let mut stmt = self.db.prepare("select id, ty, brand_id, model_id, project_id, serial, asset_no from devices order by id")?;
        let rows = stmt.query_map([], |r| {
            Ok((
                DeviceId(r.get(0)?),
                r.get::<_, String>(1)?,
                BrandID(r.get(2)?),
                ModelId(r.get(3)?),
                ProjId(r.get(4)?),
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
            ))
        })?;

        for row in rows {
            let (id, ty, brand, model, project, serial, asset_no) = row?;
            let brand = Device::raw(
                id,
                brand,
                model,
                project,
                serial,
                asset_no,
                ty.parse().unwrap(),
                DeviceStatus::Active,
            );
            self.device_m.add_device_internal(brand);
            if self.device_m.next_id.0 <= id.0 {
                self.device_m.next_id.0 = id.0 + 1;
            }
        }

        Ok(())
    }

    pub fn load_history(&mut self) -> rusqlite::Result<()> {
        let mut stmt = self.db.prepare("select device_id, time, kind, from_status, to_status, from_label, to_label from device_events order by device_id, time")?;
        let rows = stmt.query_map([], |r| {
            Ok((
                DeviceId(r.get(0)?),
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, Option<String>>(5)?,
                r.get::<_, Option<String>>(6)?,
            ))
        })?;

        for row in rows {
            let (device_id, time, kind, to_status, from_status, from_label, to_label) = row?;

            let Some(dev) = self.device_m.get_device_mut(device_id) else {
                continue;
            };

            let time = chrono::DateTime::parse_from_rfc3339(&time)
                .unwrap()
                .with_timezone(&chrono::Local);
            let kind = match kind.as_str() {
                "Created" => DeviceEventKind::Created,
                "Returned" => DeviceEventKind::Returned,
                "StatusChanged" => DeviceEventKind::StatusChanged {
                    from: from_status.unwrap().parse().unwrap(),
                    to: to_status.unwrap().parse().unwrap(),
                },
                "ProjectChanged" => DeviceEventKind::ProjectChanged {
                    from: from_label.unwrap(),
                    to: to_label.unwrap(),
                },
                _ => panic!("unknown even kind in db {}", kind),
            };

            dev.history.push(DeviceEvent { time, kind });
        }
        Ok(())
    }

    pub fn add_device(
        &mut self,
        ty: DeviceType,
        brand: BrandID,
        model: ModelId,
        project: ProjId,
        serial: impl Into<String>,
        asset_no: impl Into<String>,
        status: DeviceStatus,
    ) -> rusqlite::Result<DeviceId> {
        let id = self
            .device_m
            .add_device(ty, brand, model, project, serial, asset_no, status);

        let dev = self.device_m.get_device(id).unwrap();

        self.db.execute(
            "INSERT INTO devices
            (id, ty, brand_id, model_id, project_id, serial, asset_no)
            VALUES (?, ?, ?, ?, ?, ?, ?)",
            (
                dev.id().0,
                dev.ty.to_string(),
                dev.brand().0,
                dev.model().0,
                dev.project().0,
                &dev.serial,
                &dev.asset_no,
            ),
        )?;

        for event in &dev.history {
            self.insert_device_event(id, event)?;
        }

        Ok(id)
    }

    pub fn insert_device_event(&self, device: DeviceId, event: &DeviceEvent) -> rusqlite::Result<()> {
        let (kind, from_status, to_status, from_label, to_label) = match &event.kind {
            DeviceEventKind::Created => ("Created", None, None, None, None),

            DeviceEventKind::Returned => ("Returned", None, None, None, None),

            DeviceEventKind::StatusChanged { from, to } => (
                "StatusChanged",
                Some(from.to_string()),
                Some(to.to_string()),
                None,
                None,
            ),

            DeviceEventKind::ProjectChanged { from, to } => (
                "ProjectChanged",
                None,
                None,
                Some(from.clone()),
                Some(to.clone()),
            ),
        };

        self.db.execute(
            "INSERT INTO device_events
            (device_id, time, kind,
             from_status, to_status,
             from_label, to_label)
            VALUES (?, ?, ?, ?, ?, ?, ?)",
            (
                device.0,
                event.time.to_rfc3339(),
                kind,
                from_status,
                to_status,
                from_label,
                to_label,
            ),
        )?;

        Ok(())
    }
}
