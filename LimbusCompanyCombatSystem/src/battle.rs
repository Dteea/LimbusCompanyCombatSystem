// Doney Tran
// 11/17/26

use crate::action::*;
use crate::entity::Entity;
use rand::RngExt;

pub enum BattleResult {
    Win,
    Lose,
    Tie,
}

const MAX_ENTITES: u64 = 3;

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
        let mut rng = rand::rng();

        Self {
            turn_count: 1,
            _left_team: (0..rng.random_range(1..=MAX_ENTITES))
                .map(|_| Entity::new_random())
                .collect(),
            _right_team: (0..rng.random_range(1..=MAX_ENTITES))
                .map(|_| Entity::new_random())
                .collect(),
            actions: vec![],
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
        todo!()
    }

    pub fn add_action(&mut self, action: Action) {
        self.actions.push(action);
    }

    /// This function iterates through both the left and right teams assuming that there is at least one entity for both to go through. It will
    /// randomly select a skill and a target as as an action to currently alive entities. Use this function if you don't want to do any manual
    /// targeting and for testing quickly to see the battle.
    pub fn generate_actions(&mut self) {
        self.actions.clear();

        let mut rng = rand::rng();

        // Left team attacks right team, uncomment if you want to step through a completely random battle.
        /*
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
        */
        // Right team attacks left team
        for i in 0..self._right_team.len() {
            let skill_index = rng.random_range(0..self._right_team[i].skills.len());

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

    pub fn execute_action(&mut self, action: Action) {
        // Retrieve the skill from the attacker
        let skill = match action.attacker.team {
            Team::Left => &self._left_team[action.attacker.index].skills[action.skill_index],
            Team::Right => &self._right_team[action.attacker.index].skills[action.skill_index],
        };

        let skill = skill.clone();

        let target = match action.target.team {
            Team::Left => &mut self._left_team[action.target.index],
            Team::Right => &mut self._right_team[action.target.index],
        };

        // Apply damage
        target.take_skill_damage(&skill);
    }

    /// This function calculates the logic of the actions that is queued up for the turn. First sorting by highest speed to act first, then
    /// finding any clashes between the two teams and finally executing any actions that are non-clashing.
    pub fn resolve_actions(&mut self) {
        // Take any actions out from Battle so that for can use it to iterate through, otherwise there is a conflict with borrowing with the
        // for loop.
        let mut actions = std::mem::take(&mut self.actions);
        //println!("Number of actions: {}", actions.len());
        // sort_by_key does ascending order, so that means we sort from lowest to high. In this case with speed,
        // I want higher speed to act first, so we use reverse to sort from highest to lowest.
        // Implement speed calculation later
        actions.sort_by_key(|action| {
            let attacker = match action.attacker.team {
                Team::Left => &self._left_team[action.attacker.index],
                Team::Right => &self._right_team[action.attacker.index],
            };

            std::cmp::Reverse(attacker.speed)
        });
        let clashes = self.find_clashes(&actions);
        let mut resolved = vec![false; actions.len()];
        //println!("Number of clashes: {}", clashes.len());

        for (i, j) in clashes {
            println!("Clash found: Action {} vs Action {}", i, j);
            self.clash(&actions[i], &actions[j]);
            resolved[i] = true;
            resolved[j] = true;
        }

        // Go through and execute all non-clash actions.
        for (i, action) in actions.into_iter().enumerate() {
            println!("Action {i}: {action:?}");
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
    pub fn clash(&mut self, action1: &Action, action2: &Action) /*-> BattleResult*/
    {
        // Clash logic
        // Left entity damage > Right Entity damage, Right takes damage and vice versa
        // A Tie keeps going until a coin rolls higher than other skill or clash reaches 99

        let attacker1 = match action1.attacker.team {
            Team::Left => &self._left_team[action1.attacker.index],
            Team::Right => &self._right_team[action1.attacker.index],
        };

        let attacker2 = match action2.attacker.team {
            Team::Left => &self._left_team[action2.attacker.index],
            Team::Right => &self._right_team[action2.attacker.index],
        };

        let skill1 = attacker1.skills[action1.skill_index].clone();
        let skill2 = attacker2.skills[action2.skill_index].clone();

        if skill1.health_damage > skill2.health_damage {
            let target = match action2.attacker.team {
                Team::Left => &mut self._left_team[action2.attacker.index],
                Team::Right => &mut self._right_team[action2.attacker.index],
            };
            target.take_skill_damage(&skill1);
        } else if skill2.health_damage > skill1.health_damage {
            let target = match action1.attacker.team {
                Team::Left => &mut self._left_team[action1.attacker.index],
                Team::Right => &mut self._right_team[action1.attacker.index],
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
            Team::Left => self._left_team.iter().all(|entity| entity._is_dead()),
            Team::Right => self._right_team.iter().all(|entity| entity._is_dead()),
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

    pub fn entities_count(&self) -> usize {
        self._left_team.iter().count() + self._right_team.iter().count()
    }
}
