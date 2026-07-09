use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct OrgId(pub u32);

#[derive(Default)]
pub struct OrgManager {
    next_id: OrgId,
    orgs: HashMap<OrgId, Org>,
}

impl OrgManager {
    pub fn add_org(&mut self, name: impl Into<String>) -> OrgId {
        let id = self.next_id;
        let org = Org::new(id, name);
        self.add_org_internal(org);
        self.next_id.0 += 1;
        id
    }

    pub fn add_org_internal(&mut self, org: Org) {
        self.orgs.insert(org.id, org);
    }

    pub fn get_org(&self, id: OrgId) -> Option<&Org> {
        self.orgs.get(&id)
    }

    pub fn get_org_mut(&mut self, id: OrgId) -> Option<&mut Org> {
        self.orgs.get_mut(&id)
    }

    pub fn orgs(&self) -> impl Iterator<Item = &Org> {
        self.orgs.values()
    }
}

pub struct Org {
    id: OrgId,
    name: String,
}

impl Org {
    pub fn new(id: OrgId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
        }
    }
    pub fn id(&self) -> OrgId {
        self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
}
