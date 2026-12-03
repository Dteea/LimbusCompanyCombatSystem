// Doney Tran
// 12/2/26
// CS423

use crate::{battle::{self, Battle}};
use std::io::{self, Write};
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
                    Ui::display_battle_options(&mut battle);
                    break;
                }

                2 => {
                    println!("Exiting! Have a great day!");
                    break;
                }

                _ => break,
            }
        }
    }

    pub fn display_battle_options(battle: &mut Battle) {
        loop {
            println!("========BATTLE MENU==========");
            println!("1. Select Character");
            Ui::display_character(battle); 
            println!("2. View Battle Status");
            println!("3. End Turn");
            println!("4. Exit Battle");
            println!("========END BATTLE MENU======");
            match Ui::get_input() {
                1 => {
                    Ui::display_skill_options(battle);
                    break;
                }

                2 => {
                    Ui::display_battle(battle);
                    break;
                }

                3 => break,
                4 => break,
                _ => break,
            }
        }
    }

    pub fn display_character(battle: &mut Battle) {
        for (index, characters) in battle._left_team.iter().enumerate() {
            print!("{} {}", index+1, characters);
        }

    }
    pub fn display_skill_options(battle: &mut Battle) {
        loop {
            // for the selected character, list what skill they can pick
            println!("========SKILLS========");
            for characters in &battle._left_team {
                for skill in &characters.skills {
                    println!("{}", skill);
                }
            }
            println!("4. Clear selection and move back to battle");
            println!("======END SKILLS======");
            match Ui::get_input() {
                1 => {
                    println!("use s1");
                    break;
                }

                2 => {
                    println!("use s2");
                    break;
                }

                3 => {
                    println!("use s3");
                    break;
                }

                4 => break,
                _ => break,
            }
        }
    }
    
    pub fn display_battle(battle: &Battle) {
        for entity in 0..battle._left_team.len() {
            print!("{} {}", "■", battle._left_team[entity].name);
        }

        // Selected is always false for now since we are only controlling the left side
        for entity in 0..=battle._right_team.len() {
            println!("{} {}", "R■", entity+1);
        }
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
