// Doney Tran
// 12/2/26
// CS423

use std::io::{Write};
use std::io;
use crate::{
    action::{self},
    battle::{self, Battle},
};

pub enum BattleChoice {
    EndTurn,
    Exit,
}

#[derive(Debug, Clone)]
pub struct Ui;

impl Ui {
    pub fn display_menu() {
        loop {
            println!("======================================================");
            println!("Welcome to the Limbus Company Combat System Simulator.");
            println!("Choose your options below:");
            println!("1. Start Random Battle");
            println!("2. Quit");
            println!("======================================================");
            // Love matching, you might be able to see the swap to matching for things that were using if statements, but there might be
            // a mix if I haven't discovered that I can switch it.
            match Ui::get_input() {
                1 => {
                    let mut battle = battle::Battle::new_random();
                    Ui::run_battle(&mut battle);
                }

                2 => {
                    println!("Exiting! Have a great day!");
                    std::process::exit(0);
                }

                _ => {
                    println!("Please select 1 or 2");
                }
            }
        }
    }

    pub fn run_battle(battle: &mut Battle) {
        loop {
            println!("TURN {}", battle.turn_count);

            match Ui::display_battle_options(battle) {
                BattleChoice::Exit => {
                    println!("Leaving Battle");
                    return;
                }

                BattleChoice::EndTurn => {
                    println!("BEFORE");
                    Ui::print_teams(battle);

                    let player_actions = std::mem::take(&mut battle.actions);
                    battle.generate_actions();
                    battle.actions.extend(player_actions);
                    battle.resolve_actions();

                    println!("AFTER");
                    Ui::print_teams(battle);

                    match battle.check_victory() {
                        Some(action::Team::Left) => {
                            println!("you win!");
                            return;
                        }
                        Some(action::Team::Right) => {
                            println!("you lose...");
                            return;
                        }
                        None => battle.turn_count += 1,
                    }
                }
            }
        }
    }

    pub fn display_battle_options(battle: &mut Battle) -> BattleChoice {
        loop {
            println!("========BATTLE MENU==========");
            println!("1. Select Character");
            println!("2. View Battle Status");
            println!("3. End Turn");
            println!("4. Exit Battle");
            println!("========END BATTLE MENU======");

            match Ui::get_input() {
                1 => Ui::display_character(battle),
                2 => Ui::display_battle(battle),
                3 => return BattleChoice::EndTurn,
                4 => return BattleChoice::Exit,
                _ => println!("Please choose a number from 1 to 4"),
            }
        }
    }

    pub fn print_teams(battle: &Battle) {
        println!("TEAM 1");
        for team in &battle._left_team {
            println!("{}", team)
        }

        println!("TEAM 2");
        for team in &battle._right_team {
            println!("{}", team)
        }
    }

    pub fn display_character(battle: &mut Battle) {
        loop {
            println!("========CHARACTER MENU==========");
            for (index, characters) in battle._left_team.iter().enumerate() {
                if characters._is_dead() {
                    println!("{}. {} (DEAD)", index + 1, characters.name);
                } else {
                    println!("{}. {}", index + 1, characters.name);
                }
            }
            println!("{}. Go back to battle", battle._left_team.len() + 1);
            println!("========END CHARACTER MENU======");

            let input = Ui::get_input();

            // Exit
            if input == (battle._left_team.len() + 1) as u64 {
                return;
            }

            if input >= 1 && input <= (battle._left_team.len() as u64) {
                let selected_index = (input - 1) as usize;
                if battle._left_team[selected_index]._is_dead() {
                    println!("character unable to act");
                } else if Ui::display_skill_options(battle, selected_index) {
                    return;
                }
            } else {
                println!("Please choose a valid character.")
            }
        }
    }
    pub fn display_skill_options(battle: &mut Battle, char_index: usize) -> bool {
        loop {
            // for the selected character, list what skill they can pick
            println!("========SKILLS========");
            for (index, skill) in battle._left_team[char_index].skills.iter().enumerate() {
                println!("{}. {}", index + 1, skill);
            }
            println!("4. Go back to character menu");
            println!("======END SKILLS======");
            let input = Ui::get_input() as usize;

            match input {
                1..=3 => {
                    if Ui::display_target(battle, char_index, input - 1) {
                        return true;
                    }
                }

                4 => return false,
                _ => println!("Please select from 1 to 4"),
            }
        }
    }

    pub fn display_target(battle: &mut Battle, attacker_index: usize, skill_index: usize) -> bool {
        loop {
            println!("========TARGETS==========");
            for (index, characters) in battle._right_team.iter().enumerate() {
                if characters._is_dead() {
                    println!("{}. {} (DEAD)", index + 1, characters.name);
                } else {
                    println!("{}. {}", index + 1, characters.name);
                }
            }
            println!("{}. Go back to skill select", battle._right_team.len() + 1);
            println!("========END TARGETS MENU======");

            let input = Ui::get_input();

            // Exit
            if input == (battle._right_team.len() + 1) as u64 {
                return false;
            }

            if input >= 1 && input <= (battle._right_team.len() as u64) {
                let target_index = (input - 1) as usize;
                if battle._right_team[target_index]._is_dead() {
                    println!("That enemy is already down.");
                } else {
                    let attacker = action::EntityID::new(action::Team::Left, attacker_index);
                    let target = action::EntityID::new(action::Team::Right, (input - 1) as usize);
                    let action = action::Action::new(attacker, skill_index, target);
                    battle.add_action(action);
                    println!("Added action");
                    return true;
                }
            } else {
                println!(
                    "Please select a number from 1 to {}",
                    battle._right_team.len() + 1
                );
            }
        }
    }

    pub fn display_battle(battle: &Battle) {
        println!("Left Team");
        for entity in &battle._left_team {
            print!("■{} ", entity.name);
        }
        println!();
        println!("\nRight Team");
        for entity in &battle._right_team {
            print!("R■ {} ", entity.name);
        }
        println!();
    }

    pub fn get_input() -> u64 {
        let mut input = String::new();

        loop {
            input.clear();
            print!("Please enter in an option: ");
            io::stdout().flush().unwrap();
            io::stdin().read_line(&mut input).unwrap_or_default();
            match Ui::parse_input(&input) {
                Some(num) => return num,
                None => {
                    println!(
                        "Invalid input. Please only select from the numbers displayed on menus!"
                    )
                }
            }
        }
    }

    pub fn parse_input(input: &str) -> Option<u64> {
        let input = input.trim();
        match input.len() {
            1 => match input.parse::<u64>() {
                Ok(num) => Some(num),
                Err(_) => None,
            },
            _ => None,
        }
    }
}
