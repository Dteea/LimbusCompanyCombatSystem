// Doney Tran
// 11/17/26
// CS423

// I love random*
use colored::Colorize;
use rand::{RngExt, distr::Alphanumeric};

const MIN_DAMAGE: u64 = 5;
const MAX_DAMAGE: u64 = 15;

const MIN_STAGGER_DAMAGE: u64 = 1;
const MAX_STAGGER_DAMAGE: u64 = 10;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Skill {
    pub name: String,
    pub health_damage: u64,
    pub stagger_damage: u64,
}

/// Pretty Print with colors in terminal for the damage!
impl std::fmt::Display for Skill {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {} {}: {}, {}: {}",
            "NAME:".purple(),
            self.name.purple(),
            "DMG:".red(),
            self.health_damage,
            "STAGG_DMG:".yellow(),
            self.stagger_damage
        )
    }
}

impl Skill {
    #[allow(unused)]
    pub fn new(name: String, health_damage: u64, stagger_damage: u64) -> Self {
        Self {
            name,
            health_damage,
            stagger_damage,
        }
    }

    pub fn new_random() -> Self {
        let mut rng = rand::rng();

        Self {
            name: (&mut rng)
                .sample_iter(&Alphanumeric)
                .take(10)
                .map(char::from)
                .collect(),
            health_damage: rng.random_range(MIN_DAMAGE..=MAX_DAMAGE),
            // Implement base stagger damage depending on the skill instead of random?
            stagger_damage: rng.random_range(MIN_STAGGER_DAMAGE..=MAX_STAGGER_DAMAGE),
        }
    }
}

#[test]
fn clone_original() {
    let skill = Skill::new_random();

    assert_eq!(skill.clone(), skill);
}

#[test]
fn new_set() {
    let skill = Skill::new("Slash".to_string(), 10, 4);

    assert_eq!(skill.name, "Slash");
    assert_eq!(skill.health_damage, 10);
    assert_eq!(skill.stagger_damage, 4);
}
