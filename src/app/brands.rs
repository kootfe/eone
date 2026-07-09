use std::collections::HashMap;

use crate::EONE;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct BrandID(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ModelId(pub u32);

#[derive(Default)]
pub struct BrandManager {
    brands: HashMap<BrandID, Brand>,
    next_id: BrandID,
}

impl BrandManager {
    pub fn new() -> Self {
        Self {
            brands: HashMap::new(),
            next_id: BrandID(0),
        }
    }

    pub fn get_brand(&self, id: BrandID) -> Option<&Brand> {
        self.brands.get(&id)
    }

    pub fn get_brand_mut(&mut self, id: BrandID) -> Option<&mut Brand> {
        self.brands.get_mut(&id)
    }

    pub fn add_brand(&mut self, name: impl Into<String>) -> BrandID {
        let id = self.next_id;
        let b = Brand::new(id, name);
        self.add_brand_internal(b);
        self.next_id.0 += 1;
        id
    }

    fn add_brand_internal(&mut self, b: Brand) {
        self.brands.insert(b.id, b);
    }

    pub fn brands(&self) -> impl Iterator<Item = &Brand> {
        self.brands.values()
    }

    pub fn is_empty(&self) -> bool {
        self.brands.is_empty()
    }
}

#[derive(Default)]
pub struct Brand {
    id: BrandID,
    name: String,
    models: HashMap<ModelId, Model>,
    next_id: ModelId,
}

impl Brand {
    pub fn new(id: BrandID, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            models: HashMap::new(),
            next_id: ModelId(0),
        }
    }

    pub fn id(&self) -> BrandID {
        self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn add_model(&mut self, name: impl Into<String>) -> ModelId {
        let id = self.next_id;
        let new_model = Model::new(id, self.id, name);
        self.add_model_internal(new_model);
        self.next_id.0 += 1;
        id
    }

    fn add_model_internal(&mut self, m: Model) {
        self.models.insert(m.id, m);
    }

    pub fn models(&self) -> impl Iterator<Item = &Model> {
        self.models.values()
    }

    pub fn get_model(&self, id: ModelId) -> Option<&Model> {
        self.models.get(&id)
    }

    pub fn get_model_mut(&mut self, id: ModelId) -> Option<&mut Model> {
        self.models.get_mut(&id)
    }

    pub fn is_empty(&self) -> bool {
        self.models.is_empty()
    }
}

#[derive(Clone, Default)]
pub struct Model {
    id: ModelId,
    owner: BrandID,
    name: String,
}

impl Model {
    pub fn new(id: ModelId, owner: BrandID, name: impl Into<String>) -> Self {
        Self {
            id,
            owner,
            name: name.into(),
        }
    }

    pub fn id(&self) -> ModelId {
        self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl EONE {
    pub fn load_brands(&mut self) -> rusqlite::Result<()> {
        let mut stmt = self.db.prepare("select id, name from brands order by id")?;
        let rows = stmt.query_map([], |r| Ok((BrandID(r.get(0)?), r.get::<_, String>(1)?)))?;

        for row in rows {
            let (id, name) = row?;
            let brand = Brand::new(id, name);
            self.brand_m.add_brand_internal(brand);
            if self.brand_m.next_id.0 <= id.0 {
                self.brand_m.next_id.0 = id.0 + 1;
            }
        }

        Ok(())
    }

    pub fn load_models(&mut self) -> rusqlite::Result<()> {
        let mut stmt = self.db.prepare("select id, brand_id, name from models")?;
        let rows = stmt.query_map([], |r| Ok((ModelId(r.get(0)?), (BrandID(r.get(1)?)), r.get::<_, String>(2)?)))?;

        for row in rows {
            let (id, bid, name) = row?;
            let Some(brand) = self.brand_m.get_brand_mut(bid) else {
                continue;
            };

            brand.add_model_internal(Model::new(id, bid, name));

            if brand.next_id.0 <= id.0 {
                brand.next_id.0 = id.0 + 1;
            }
        }

        Ok(())
    }

    pub fn add_brand(&mut self, name: impl Into<String>) -> rusqlite::Result<BrandID> {
        let id = self.brand_m.add_brand(name);
        let b = self.brand_m.get_brand(id).unwrap();
        self.db.execute("insert into brands(id, name) values (?, ?)", (b.id().0, b.name()))?;
        Ok(id)
    }
    
    pub fn add_model(&mut self, brand: BrandID, name: impl Into<String>) -> rusqlite::Result<ModelId> {
        let id = self.brand_m.get_brand_mut(brand).unwrap().add_model(name);
        let m = self.brand_m.get_brand(brand).unwrap().get_model(id).unwrap();
        self.db.execute("insert into models(id, brand_id, name) values (?, ?, ?)", (m.id().0, brand.0, m.name()))?;
        Ok(id)
    }
}

