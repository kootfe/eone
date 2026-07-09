use std::collections::HashMap;

use crate::EONE;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ProjId(pub u32);

#[derive(Default)]
pub struct ProjManager {
    next_id: ProjId,
    projs: HashMap<ProjId, Proj>,
}

impl ProjManager {
    pub fn add_proj(&mut self, name: impl Into<String>, pos: impl Into<String>) -> ProjId {
        let id = self.next_id;
        let p = Proj::new(id, name, pos);
        self.add_proj_internal(p);
        self.next_id.0 += 1;
        id
    }

    pub fn add_proj_internal(&mut self, p: Proj) {
        self.projs.insert(p.id, p);
    }

    pub fn get_project(&self, id: ProjId) -> Option<&Proj> {
        self.projs.get(&id)
    }

    pub fn get_project_mut(&mut self, id: ProjId) -> Option<&mut Proj> {
        self.projs.get_mut(&id)
    }

    pub fn projects(&self) -> impl Iterator<Item = &Proj> {
        self.projs.values()
    }
}

pub struct Proj {
    id: ProjId,
    name: String,
    pos: String,
}

impl Proj {
    pub fn new(id: ProjId, name: impl Into<String>, pos: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            pos: pos.into(),
        }
    }
    pub fn id(&self) -> ProjId {
        self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn pos(&self) -> &str {
        &self.pos
    }
}

impl EONE {
    pub fn load_project(&mut self) -> rusqlite::Result<()> {
        let mut stmt = self.db.prepare("select id, name, pos from projects")?;
        let rows = stmt.query_map([], |r| Ok((
                    ProjId(r.get(0)?),
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
        )))?;

        for row in rows {
            let (id, name, pos) = row?;
            let proj = Proj::new(id, name, pos);
            self.proj_m.add_proj_internal(proj);

            if self.proj_m.next_id.0 <= id.0 {
                self.proj_m.next_id.0 = id.0 + 1;
            }

        }
        Ok(())
    }

    pub fn add_project(&mut self, name: impl Into<String>, pos: impl Into<String>) -> rusqlite::Result<ProjId> {
        let id = self.proj_m.add_proj(name, pos);
        let b = self.proj_m.get_project(id).unwrap();
        self.db.execute("insert into projects(id, name, pos) values (?, ?, ?)", (b.id().0, b.name(), b.pos()))?;
        Ok(id)
    }
}
