// Doney Tran
// 12/2/26
// CS423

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
            match Ui::get_input() {
                1 => {
                    println!("hello");
                    break
                }

                2 => {
                    println!("Exiting! Have a great day!");
                    break
                }
                
                _ => {
                    break
                }
            }
        }
    }

    pub fn battle_menu() {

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
                    println!("Invalid input. Please only select from the numbers displayed on menus!")
                    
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
            }
            _ => None
        }
    }

}