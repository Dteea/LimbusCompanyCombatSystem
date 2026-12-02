// Doney Tran
// 11/17/26

use crate::action::*;
use crate::entity::Entity;
use rand::RngExt;
use std::thread;
use std::time::Duration;
//use rand::RngExt;

pub enum BattleResult {
    Win,
    Lose,
    Tie,
}

const MAX_ENTITES: u64 = 5;

/// This struct has components that make up a battle. An example battle starts like this:
/// We have Entities on the left side fighting against Entities on the right side. The battle will be keeping track of the game
/// state, applying logic such as ordering entities depending on speed, targetting behaviors, applying affects during combat, and
/// calculating the ordering of when each action should take place.
/// Left is the main team where you will be controlling your characters.
#[derive(Debug, Clone)]
pub struct Battle {
    pub turn_count: u64,
    pub _left_team: Vec<Entity>,
    pub _right_team: Vec<Entity>,
    pub actions: Vec<Action>,
    // Work ok targetting and redirection of skills later if possible
    //_targets: u64
    // move random function into here if implementing coins on skills.
}

impl Battle {
    pub fn new(_left_team: Vec<Entity>, _right_team: Vec<Entity>, actions: Vec<Action>) -> Self {
        Self {
            // Turn always start at 1
            turn_count: 1,
            _left_team,
            _right_team,
            actions,
        }
    }
    pub fn new_random() -> Self {
        //let mut rng = rand::rng();

        Self {
            turn_count: 1,
            _left_team: vec![
                Entity::new_random(); 1
                //rng.clone().random_range(1..=MAX_ENTITES) as usize
            ],
            _right_team: vec![
                Entity::new_random(); 1
                //rng.clone().random_range(1..=MAX_ENTITES) as usize
            ],
            actions: vec![],
        }
    }

    // TODO: Figure out how to pick which skill to use, and check
    // Suppose to use rng for coins, but for now keep simple
    // Maybe return the index of which entity won
    // Don't know if I should call clash a bunch of times or do it
    // all at once, probably stick to the first
    //pub fn clash_team(&mut self) {todo!()}
    pub fn clash(left: &mut Entity, right: &mut Entity) -> BattleResult {
        // For now test with skill 1
        // Clash logic
        // Left entity damage > Right Entity damage, Right takes damage and vice versa
        // A Tie keeps going until a coin rolls higher than other skill or clash reaches 99
        if left.skills[0].health_damage > right.skills[0].health_damage {
            right.take_skill_damage(&left.skills[0]);
            BattleResult::Win
        } else if right.skills[0].health_damage > left.skills[0].health_damage {
            left.take_skill_damage(&right.skills[0]);
            BattleResult::Lose
        } else {
            println!("tie");
            BattleResult::Tie
        }
    }

    pub fn start(&mut self) /* -> u64*/
    {
        // Logic should work like this:
        // Battles always start turn 1
        // User inputs what they want to do
        // When input is finalized, begin calculation logic
        // Apply status effects
        // Clash against entities, if either of their hp falls to 0, remove them from the vector.
        // When there is no entites in the vector, the corresponding team wins. In this case if left is empty, you lose!
        loop {
            // Delay so you can see what is happening, eventually pause and wait on user input.
            thread::sleep(Duration::from_millis(500));

            println!("{}", self._left_team[0]);
            println!("{}", self._right_team[0]);
            // User input
            self.calculate();

            self.turn_count += 1;

            // Last team standing wins the battle.
            if self._left_team.is_empty() {
                println!("You lose...");
                break;
            } else if self._right_team.is_empty() {
                println!("You win!");
                break;
            }
        }
    }

    pub fn calculate(&mut self) {
        // For loop to cycle if there is a tie
        Battle::clash(&mut self._left_team[0], &mut self._right_team[0]);
        if self._left_team[0]._is_dead() {
            self._left_team.pop();
        } else if self._right_team[0]._is_dead() {
            self._right_team.pop();
        }
    }

    pub fn add_action(&mut self, action: Action) {
        self.actions.push(action);
    }

    pub fn execute_action(&mut self, action: Action) {
        // Retrieve the skill from the attacker
        let skill = match action.attacker.team {
            Team::Left => &self._left_team[action.attacker.index].skills[action.skill_index],
            Team::Right => &self._right_team[action.attacker.index].skills[action.skill_index],
        };

        // Clone the skill so we can mutably borrow the target
        let skill = skill.clone();

        // Retrieve the target
        let target = match action.target.team {
            Team::Left => &mut self._left_team[action.target.index],
            Team::Right => &mut self._right_team[action.target.index],
        };

        // Apply damage
        target.take_skill_damage(&skill);
    }

    pub fn resolve_actions(&mut self) {
        // Take any actions out from Battle so that for can use it to iterate through, otherwise there is a conflict with borrowing with the
        // for loop.
        let mut actions = std::mem::take(&mut self.actions);

        // sort_by_key does ascending order, so that means we sort from lowest to high. In this case with speed,
        // I want higher speed to act first, so we use reverse to sort from highest to lowest.
        actions.sort_by_key(|action| {
            let attacker = match action.attacker.team {
                Team::Left => &self._left_team[action.attacker.index],
                Team::Right => &self._right_team[action.attacker.index],
            };

            std::cmp::Reverse(attacker.speed)
        });

        // Go through and execute all actions.
        for action in actions {
            self.execute_action(action);
        }
    }

    pub fn generate_actions(&mut self) {
        self.actions.clear();

        let mut rng = rand::rng();

        // Left team attacks right team
        for i in 0..self._left_team.len() {
            let skill_index = rng.random_range(0..self._left_team[i].skills.len());

            let alive_targets: Vec<usize> = self
                ._right_team
                .iter()
                .enumerate()
                .filter(|(_, entity)| !entity._is_dead())
                .map(|(index, _)| index)
                .collect();

            if alive_targets.is_empty() {
                break;
            }

            let target_index = alive_targets[rng.random_range(0..alive_targets.len())];

            self.actions.push(Action::new(
                EntityID {
                    team: Team::Left,
                    index: i,
                },
                skill_index,
                EntityID {
                    team: Team::Right,
                    index: target_index,
                },
            ));
        }

        // Right team attacks left team
        for i in 0..self._right_team.len() {
            let skill_index = rng.random_range(0..self._left_team[i].skills.len());

            let alive_targets: Vec<usize> = self
                ._left_team
                .iter()
                .enumerate()
                .filter(|(_, entity)| !entity._is_dead())
                .map(|(index, _)| index)
                .collect();

            if alive_targets.is_empty() {
                break;
            }

            let target_index = alive_targets[rng.random_range(0..alive_targets.len())];
            self.actions.push(Action::new(
                EntityID {
                    team: Team::Right,
                    index: i,
                },
                skill_index,
                EntityID {
                    team: Team::Left,
                    index: target_index,
                },
            ));
        }
    }

    pub fn is_team_dead(&self, team: Team) -> bool {
        match team {
            Team::Left => self._left_team.iter().all(|entity| entity._is_dead()),
            Team::Right => self._right_team.iter().all(|entity| entity._is_dead()),
        }
    }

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
