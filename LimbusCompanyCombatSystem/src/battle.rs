// Doney Tran
// 11/17/26

use crate::action::*;
use crate::entity::Entity;
use rand::RngExt;

const MAX_ENTITES: u64 = 2;

/// This struct has components that make up a battle. An example battle starts like this:
/// We have Entities on the left side fighting against Entities on the right side. The battle will be keeping track of the game
/// state, applying logic such as ordering entities depending on speed, targetting behaviors, applying affects during combat, and
/// calculating the ordering of when each action should take place.
/// Left is the main team where you will be controlling your characters.
#[derive(Debug, Clone)]
pub struct Battle {
    pub turn_count: u64,
    pub left_team: Vec<Entity>,
    pub right_team: Vec<Entity>,
    pub actions: Vec<Action>,
    // move random function into here if implementing coins on skills.
}

impl Battle {
    // Might just get rid of this
    #[allow(unused)]
    pub fn new(left_team: Vec<Entity>, right_team: Vec<Entity>, actions: Vec<Action>) -> Self {
        Self {
            // Turn always start at 1
            turn_count: 1,
            left_team,
            right_team,
            actions,
        }
    }

    /// This function creates a random battle to play on. You can adjust it with the parameters and consts provided.
    pub fn new_random() -> Self {
        let mut rng = rand::rng();

        Self {
            turn_count: 1,
            left_team: (0..rng.random_range(1..=MAX_ENTITES))
                .map(|_| Entity::new_random())
                .collect(),
            right_team: (0..rng.random_range(1..=MAX_ENTITES))
                .map(|_| Entity::new_random())
                .collect(),
            actions: vec![],
        }
    }

    /// This is a helper function to add an action to the battle struct.
    pub fn add_action(&mut self, action: Action) {
        self.actions.push(action);
    }

    /// This function iterates through right team assuming that there is at least one entity to go through. It will
    /// randomly select a skill and a target on the left team as as an action to currently alive entities.
    /// Use this function if you don't want to do any manual targeting and for testing quickly to see the battle.
    pub fn generate_actions(&mut self) {
        //
        //self.actions.clear();

        let mut rng = rand::rng();

        // Right team attacks left team
        // Loop through all entities on the right team, randomly pick a skill from the 3, then find all the alive targets
        // from the left team, then queue up an action.
        for i in 0..self.right_team.len() {
            let skill_index = rng.random_range(0..self.right_team[i].skills.len());

            let alive_targets: Vec<usize> = self
                .left_team
                .iter()
                .enumerate()
                .filter(|(_, entity)| !entity._is_dead())
                .map(|(index, _)| index)
                .collect();

            if alive_targets.is_empty() {
                break;
            }

            let target_index = alive_targets[rng.random_range(0..alive_targets.len())];

            let action = Action::new(
                EntityID {
                    team: Team::Right,
                    index: i,
                },
                skill_index,
                EntityID {
                    team: Team::Left,
                    index: target_index,
                },
            );

            self.add_action(action);
        }
    }

    /// This function will take an action and match it with the target and the attacker. The skill is then applied to the target
    /// which in this version, just takes the amount of damage from the skill.
    pub fn execute_action(&mut self, action: Action) {
        // Retrieve the skill from the attacker
        let skill = match action.attacker.team {
            Team::Left => &self.left_team[action.attacker.index].skills[action.skill_index],
            Team::Right => &self.right_team[action.attacker.index].skills[action.skill_index],
        };

        let skill = skill.clone();

        let target = match action.target.team {
            Team::Left => &mut self.left_team[action.target.index],
            Team::Right => &mut self.right_team[action.target.index],
        };

        // Apply damage
        target.take_skill_damage(&skill);
    }

    /// This function calculates the logic of the actions that is queued up for the turn. First sorting by highest speed to act first, then
    /// finding any clashes between the two teams and finally executing any actions that are non-clashing.
    pub fn resolve_actions(&mut self) {
        // Take any actions out from Battle so that for can use it to iterate through, otherwise there is a conflict with consuming with the
        // for loop, tried doing it without, but too many headaches.
        let mut actions = std::mem::take(&mut self.actions);
        //println!("Number of actions: {}", actions.len());

        // sort_by_key does ascending order, so that means we sort from lowest to high. In this case with speed,
        // I want higher speed to act first, so we use reverse to sort from highest to lowest.
        // Implement speed calculation later
        actions.sort_by_key(|action| {
            let attacker = match action.attacker.team {
                Team::Left => &self.left_team[action.attacker.index],
                Team::Right => &self.right_team[action.attacker.index],
            };

            std::cmp::Reverse(attacker.speed)
        });
        let clashes = self.find_clashes(&actions);
        let mut resolved = vec![false; actions.len()];
        //println!("Number of clashes: {}", clashes.len());

        for (i, j) in clashes {
            //println!("Clash found: Action {} vs Action {}", i, j);
            self.clash(&actions[i], &actions[j]);
            resolved[i] = true;
            resolved[j] = true;
        }

        // Go through and execute all non-clash actions.
        for (i, action) in actions.into_iter().enumerate() {
            //println!("Action {i}: {action:?}");
            if !resolved[i] {
                self.execute_action(action);
            }
        }
    }

    // CLASH METHODS BELOW
    // Suppose to use rng for coins, but for now keep simple
    /// This function takes in two actions and expands it, finding which entity it belongs to and assigning it to attacker 1 and 2.
    /// It will then check the skill damage between the two entities and choose the one that has a higher damage value. The higher skill damage
    /// value will be subtracted to the entity that lost.
    pub fn clash(&mut self, action1: &Action, action2: &Action) {
        // Clash logic
        // Left entity damage > Right Entity damage, Right takes damage and vice versa
        // A Tie keeps going until a coin rolls higher than other skill or clash reaches 99

        // Index out of bounds bug.
        let attacker1 = match action1.attacker.team {
            Team::Left => &self.left_team[action1.attacker.index],
            Team::Right => &self.right_team[action1.attacker.index],
        };

        let attacker2 = match action2.attacker.team {
            Team::Left => &self.left_team[action2.attacker.index],
            Team::Right => &self.right_team[action2.attacker.index],
        };

        let skill1 = attacker1.skills[action1.skill_index].clone();
        let skill2 = attacker2.skills[action2.skill_index].clone();

        if skill1.health_damage > skill2.health_damage {
            let target = match action2.attacker.team {
                Team::Left => &mut self.left_team[action2.attacker.index],
                Team::Right => &mut self.right_team[action2.attacker.index],
            };
            target.take_skill_damage(&skill1);
        } else if skill2.health_damage > skill1.health_damage {
            let target = match action1.attacker.team {
                Team::Left => &mut self.left_team[action1.attacker.index],
                Team::Right => &mut self.right_team[action1.attacker.index],
            };
            target.take_skill_damage(&skill2);
        } else {
            println!("Clash tie!");
        }
    }

    /// This is a helper function to determine if an entity from the left and right team are attacking each other. It returns true if
    /// they are, otherwise false.
    pub fn is_clash(&self, action1: &Action, action2: &Action) -> bool {
        if action1.target == action2.attacker && action2.target == action1.attacker {
            return true;
        }
        false
    }

    /// This function loops through and checks all queued up actions for the turn and tries to find any clashes. If one is found, it is
    /// pushed into a clashes vector that has tuples of the indexes and return it as a vector.
    pub fn find_clashes(&self, actions: &[Action]) -> Vec<(usize, usize)> {
        let mut clashes = Vec::new();

        // Look through current actions in the vector
        for i in 0..actions.len() {
            // (i + 1) because we are not interested in comparing against the action itself, find unique pairs
            for j in (i + 1)..actions.len() {
                let action1 = &actions[i];
                let action2 = &actions[j];

                if self.is_clash(action1, action2) {
                    clashes.push((i, j));
                }
            }
        }
        clashes
    }

    // Important but misc functions for battle
    /// This is a helper function to check through each team to see if the whole team has all its entity's hp is 0. It will return true if that is
    /// the case, otherwise there are still remaining entities that can act.
    pub fn is_team_dead(&self, team: Team) -> bool {
        match team {
            Team::Left => self.left_team.iter().all(|entity| entity._is_dead()),
            Team::Right => self.right_team.iter().all(|entity| entity._is_dead()),
        }
    }

    /// This is a helper function to see if either team has won. Winning means all entities of one team are dead (0 hp).
    /// It will return an option that contains the winning team as an enum. Otherwise None is returned.
    pub fn check_victory(&self) -> Option<Team> {
        if self.is_team_dead(Team::Left) {
            Some(Team::Right)
        } else if self.is_team_dead(Team::Right) {
            Some(Team::Left)
        } else {
            None
        }
    }
}

#[test]
fn new_empty_battle() {
    let battle = Battle::new(vec![], vec![], vec![]);

    assert!(battle.left_team.is_empty());
    assert!(battle.right_team.is_empty());
    assert!(battle.actions.is_empty());
}

// This test can depend on what you tune for the provided const parameters.
#[test]
fn random_battle_is_accurate() {
    let battle = Battle::new_random();

    assert_eq!(battle.left_team.iter().count(), battle.left_team.len());
    assert_eq!(battle.right_team.iter().count(), battle.right_team.len());
    assert!(battle.actions.is_empty());
}
