// Doney Tran
// 12/2/26
// CS423

extern crate colored;
use colored::Colorize;

use crate::{
    action::{self},
    battle::{self, Battle},
};
use std::io;
use std::io::Write;

pub enum BattleChoice {
    EndTurn,
    Exit,
}

#[derive(Debug, Clone)]
pub struct Ui;

impl Ui {
    /// This function displays all the options to choose from. Currently I have it setup so that it will generate
    /// random teams on both sides so that you don't have to come up with them and also to test everything out and see if
    /// the combat works correctly.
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

    /// This function actually kicks off the battle between both teams. It will show the turn count and print out
    /// The status of entites on both sides. It continues until one team achieves victory and will print out a message
    /// that you won. You will be then taken back to the main display menu to either continue or exit the program.
    pub fn run_battle(battle: &mut Battle) {
        loop {
            println!("TURN {}", battle.turn_count);
            battle.generate_actions();
            match Ui::display_battle_options(battle) {
                BattleChoice::Exit => {
                    println!("Leaving Battle");
                    return;
                }

                BattleChoice::EndTurn => {
                    println!("BEFORE");
                    Ui::display_team(battle);

                    // Lazy way just separate the player actions then generate for the right team and put it back. Bandaid solution.
                    let player_actions = std::mem::take(&mut battle.actions);
                    battle.actions.extend(player_actions);
                    battle.resolve_actions();
                    battle.actions.clear();

                    println!("AFTER");
                    Ui::display_team(battle);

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

    /// This function displays the options that the player(left team) can take. Depending on choice,
    /// It will return an enum to signal to the battle to end a turn or to exit.
    pub fn display_battle_options(battle: &mut Battle) -> BattleChoice {
        loop {
            Ui::display_queued_actions(battle);

            println!("{}", "========BATTLE MENU==========".bright_blue());
            println!("{}", "1. Select Character".bright_blue());
            println!("{}", "2. View Battle Status".bright_blue());
            println!("{}", "3. End Turn".bright_blue());
            println!("{}", "4. Exit Battle".bright_blue());
            println!("{}", "========END BATTLE MENU======".bright_blue());

            match Ui::get_input() {
                1 => Ui::display_character(battle),
                2 => Ui::display_battle(battle),
                3 => return BattleChoice::EndTurn,
                4 => return BattleChoice::Exit,
                _ => println!("Please choose a number from 1 to 4"),
            }
        }
    }

    /// This is a helper function that loops through both teams' entities in the battle.
    pub fn display_team(battle: &Battle) {
        println!("TEAM 1");
        for team in &battle._left_team {
            println!("{}", team)
        }

        println!("TEAM 2");
        for team in &battle._right_team {
            println!("{}", team)
        }
    }

    /// This function displays all of the player's (left team's) entities including dead ones. Again like the rest
    /// of the displays, you can navigate back to the battle whenever you want to.
    // Debating if dead entites should be removed from the vector and also just skip displaying them. Don't think I have
    // enough time to make that logic happen, make game = very hard.
    pub fn display_character(battle: &mut Battle) {
        loop {
            println!("========CHARACTER MENU==========");
            for (index, characters) in battle._left_team.iter().enumerate() {
                if characters._is_dead() {
                    println!("{}. {} (DEAD)", index + 1, characters.name.green());
                } else {
                    println!("{}. {}", index + 1, characters.name.green());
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

    /// This function will display all the skills the selected character has, should always be 3 printed. It returns true
    /// if a skill was selected to be passed on for other functions to make decisions. Otherwise false.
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

    /// This function displays all the targets (right team) and also will display the dead entities as well. It returns true
    /// if a target was selected. Again the bool is used for other functions to make decision and also when to navigate back.
    pub fn display_target(battle: &mut Battle, attacker_index: usize, skill_index: usize) -> bool {
        loop {
            println!("========TARGETS==========");
            for (index, characters) in battle._right_team.iter().enumerate() {
                if characters._is_dead() {
                    println!("{}. {} (DEAD)", index + 1, characters.name.red());
                } else {
                    println!("{}. {}", index + 1, characters.name.red());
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
                    //println!("Added action");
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

    pub fn display_queued_actions(battle: &Battle) {
        let mut has_player_action = false;

        println!("=====BATTLE ACTIONS=====");

        println!("PLAYER");
        for action in &battle.actions {
            if action.attacker.team != action::Team::Left {
                continue;
            }

            let attacker = &battle._left_team[action.attacker.index];
            let skill = &attacker.skills[action.skill_index];
            let target = &battle._right_team[action.target.index];

            println!(
                "{} -> {} -> {}",
                attacker.name.green(),
                skill,
                target.name.red()
            );
            has_player_action = true;
        }

        if !has_player_action {
            println!("No current actions.");
        }

        /*
        println!("=====CURRENT PLAYER ACTION=====");
        for action in &battle.actions {
            if action.attacker.team == action::Team::Left {
                println!(
                    "{} -> {} -> {}",
                    &battle._left_team[action.attacker.index].name,
                    &battle._left_team[action.attacker.index].skills[action.skill_index],
                    &battle._right_team[action.target.index].name
                );
            } else {
                println!("No current actions.");
                break;
            }
        }
        println!("=====END CURRENT PLAYER ACTION=====");
        */
        println!("{}", "===== ENEMY ACTION=====".red());
        for action in &battle.actions {
            if action.attacker.team == action::Team::Right {
                println!(
                    "{} -> {} -> {}",
                    &battle._right_team[action.attacker.index].name.red(),
                    &battle._right_team[action.attacker.index].skills[action.skill_index],
                    &battle._left_team[action.target.index].name.green()
                );
            }
        }
        println!("{}", "===== END ENEMY ACTION=====".red());

        println!("=====END BATTLE ACTION=====");
    }

    // Old function when I first wrote what I thought the battle should look like, display turns out to be really difficult layout wise
    // so I think I'll keep it simple. Was gonna do all the layout stuff with the Ratatui crate.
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

    /// This function is the main entry for players to select and navigate through the program. For now we will
    /// only accept numbers 1-9 and any other input is rejected. It returns the number entered.
    pub fn get_input() -> u64 {
        let mut input = String::new();

        loop {
            input.clear();
            print!("{}", "Please enter in an option: ".bright_green());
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

    /// This helper function works with the user input to make sure that a number is entered in and that
    /// we will only accept one digit. It returns a u64 option.
    pub fn parse_input(input: &str) -> Option<u64> {
        let input = input.trim();

        if input.len() == 1 {
            input.parse::<u64>().ok()
        } else {
            None
        }
    }
}

#[test]
fn parse_test() {
    let i1 = Ui::parse_input("1");
    let i2 = Ui::parse_input("98");
    let i3 = Ui::parse_input("1hello");
    let i4 = Ui::parse_input("wwwhj");
    let i5 = Ui::parse_input("   ");
    assert_eq!(i1, Some(1));
    assert_eq!(i2, None);
    assert_eq!(i3, None);
    assert_eq!(i4, None);
    assert_eq!(i5, None);
}
