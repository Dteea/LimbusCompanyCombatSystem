#[derive(Debug, Clone, PartialEq)]
pub enum Team {
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EntityID {
    pub team: Team,
    pub index: usize,
}

#[derive(Debug, Clone)]
pub struct Action {
    pub attacker: EntityID,
    pub skill_index: usize,
    pub target: EntityID,
}

impl Action {
    pub fn new(attacker: EntityID, skill_index: usize, target: EntityID) -> Self {
        Self {
            attacker,
            skill_index,
            target,
        }
    }
}
