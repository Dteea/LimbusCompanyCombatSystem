// Doney Tran
// 12/2/26
// CS423

use crate::action::*;
use std::io::{self, Write};
#[derive(Debug, Clone)]
pub struct Ui;

impl Ui {
    pub fn display_menu() {
        loop {
            println!("Welcome to the Limbus Company Combat System Simulator.");
            println!("Choose your options below:");
            println!("1. Start Random Battle");
            println!("2. Quit");
            // Love matching, you might be able to see the swap to matching for things that were using if statements, but there might be
            // a mix if I haven't discovered that I can switch it.
            match Ui::get_input() {
                1 => {
                    println!("hello");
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

    pub fn display_battle_options() {
        loop {
            println!("1. Select Character");
            println!("2. View Battle Status");
            println!("3. End Turn");
            println!("4. Exit Battle");
            match Ui::get_input() {
                1 => {
                    println!("hello");
                    break;
                }

                2 => {
                    println!("Exiting! Have a great day!");
                    break;
                }

                3 => break,
                4 => break,
                _ => break,
            }
        }
    }

    pub fn display_entity_options() {
        loop {
            
            // for n amount of characters on left team, display their name
            println!("1. Select Character");
            println!("2. View Battle Status");
            println!("3. End Turn");
            println!("4. Exit Battle");
            match Ui::get_input() {
                1 => {
                    println!("hello");
                    break;
                }

                2 => {
                    println!("Exiting! Have a great day!");
                    break;
                }

                3 => break,
                4 => break,
                _ => break,
            }
        }
    }

    pub fn display_skill_options() {
        loop {
            
            // for n amount of characters on left team, display their name
            println!("1. Select Character");
            println!("2. View Battle Status");
            println!("3. End Turn");
            println!("4. Exit Battle");
            match Ui::get_input() {
                1 => {
                    println!("hello");
                    break;
                }

                2 => {
                    println!("Exiting! Have a great day!");
                    break;
                }

                3 => break,
                4 => break,
                _ => break,
            }
        }
    }
    /* 
    pub fn display_battle(battle: &battle) {
        for entity in &battle._left_team {
            Ui::display_entity(false, entity);
        }

        // Selected is always false for now since we are only controlling the left side 
        for entity in &battle._right_team {
            Ui::display_entity(false, entity);
        }
    }
    */
    pub fn display_entity(selected: bool, id: &EntityID) {
        let entity = match id.team {
            Team::Left => "■",
            Team::Right => "R■",
        };

        print!("{}", entity);

        match selected {
            true => {
                print!(" ▲ ");
            }

            false => {
                print!("   ");
            }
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
