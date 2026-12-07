// Doney Tran
// 11/17/26
// CS423

use crate::skills::*;
use rand::{RngExt, distr::Alphabetic};

// Default constants to change the random range of generating a random entity with it's attributes. Change it however you like!
// May make this into inputs for program or have another function handle it.
//const MIN_SANITY: i64 = -45;
//const MAX_SANITY: i64 = 45;

const MIN_HP: u64 = 10;
const MAX_HP: u64 = 20;

const MIN_STAGGER_HP: u64 = 30;
const MAX_STAGGER_HP: u64 = 50;

// Set to random number for now, but the gameplay loop will change it every turn in the battle based on rng.
const MIN_SPEED: u64 = 1;
const MAX_SPEED: u64 = 7;

/// This struct describes what an "Entity" is for this project. Most of the fields are unsigned and do not need negative values except for sanity
/// which is one of the unique mechanics.
#[derive(Debug, Clone)]
pub struct Entity {
    pub name: String,
    pub health: u64,
    pub stagger_health: u64,
    pub sanity: i64,
    pub speed: u64,
    pub skills: [Skill; 3],
}

impl std::fmt::Display for Entity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(
            f,
            "| {:^15} | {:^8} | {:^12} | {:^8} | {:^8} |",
            "NAME", "HP", "STAGGER_HP", "SP", "SPEED"
        )?;

        writeln!(
            f,
            "|{:-<17}|{:-<10}|{:-<14}|{:-<10}|{:-<10}|",
            "", "", "", "", ""
        )?;

        writeln!(
            f,
            "| {:^15} | {:^8} | {:^12} | {:^8} | {:^8} |",
            self.name, self.health, self.stagger_health, self.sanity, self.speed
        )?;

        Ok(())
    }
}

impl Entity {
    // Construct Entity based on values passed in.
    #[allow(unused)]
    pub fn new(
        name: String,
        health: u64,
        stagger_health: u64,
        sanity: i64,
        speed: u64,
        skills: [Skill; 3],
    ) -> Self {
        Self {
            name,
            health,
            stagger_health,
            sanity,
            speed,
            skills,
        }
    }

    /// This method can be used to generate a random entity with random attributes. You can tweak the ranges
    /// directly here in the method for your needs. Defaults are provided with the consts.
    pub fn new_random() -> Self {
        // Seeding stuff
        let mut rng = rand::rng();

        Self {
            // Might need to find a better way instead of cloning.
            // *Play around with clone and rand::rng to see which one is better
            // Create a random alphanumeric name that is 10 characters long with iterators!
            // Neat field init that I didn't know about so I don't have to create variables and then add them here, but I might mix and match
            // for code clarity if it needs to be
            name: (&mut rng)
                .sample_iter(&Alphabetic)
                // Can replace with better name generator or change the length of random string.
                .take(10)
                .map(char::from)
                .collect(),
            health: rng.random_range(MIN_HP..=MAX_HP),
            stagger_health: rng.random_range(MIN_STAGGER_HP..=MAX_STAGGER_HP),
            // Sanity starts at 0 and can go negative or positive, up to 100. It helps determine if the skill will land or not
            sanity: 0,
            speed: rng.random_range(MIN_SPEED..=MAX_SPEED),
            skills: [
                Skill::new_random(),
                Skill::new_random(),
                Skill::new_random(),
            ],
        }
    }

    /// This method takes in a damage source and subtracts it from the Entity's health and stagger health. Mainly for
    /// testing
    #[allow(unused)]
    pub fn take_damage(&mut self, health_damage: u64, stagger_damage: u64) {
        self.health = self.health.saturating_sub(health_damage);
        self.stagger_health = self.stagger_health.saturating_sub(stagger_damage);
    }

    /// This method takes in a damage source in the form of a skill and subtracts it from the Entity's health and stagger health.
    pub fn take_skill_damage(&mut self, skill: &Skill) {
        self.health = self.health.saturating_sub(skill.health_damage);
        self.stagger_health = self.stagger_health.saturating_sub(skill.stagger_damage);
    }

    pub fn _is_dead(&self) -> bool {
        self.health == 0
    }
}

#[test]
fn take_dmg_subtracts() {
    let name = "testing".to_string();
    let health = 100;
    let stagger_health = 50;
    let sanity = 0;
    let speed = 3;
    let skills = [
        Skill::new("Spiral Swing".to_string(), 10, 10),
        Skill::new_random(),
        Skill::new_random(),
    ];
    let mut e = Entity::new(name, health, stagger_health, sanity, speed, skills);

    let name = "testing2".to_string();
    let health = 50;
    let stagger_health = 50;
    let sanity = 0;
    let speed = 1;
    let skills = [
        Skill::new("Slash".to_string(), 10, 10),
        Skill::new_random(),
        Skill::new_random(),
    ];
    let mut e2 = Entity::new(name, health, stagger_health, sanity, speed, skills);

    e.take_damage(10, 10);
    assert_eq!(e.health, 90);
    assert_eq!(e.stagger_health, 40);

    e2.take_skill_damage(&e.skills[0]);
    assert_eq!(e2.health, 40);
    assert_eq!(e2.stagger_health, 40);
}
