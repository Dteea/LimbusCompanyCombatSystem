// Doney Tran
// 11/4/26
// CS423

// TODO: For feature, add coloring to terminal using either owo-colors or colored cargo crate. Look at Rust interface UI's for terminal.
#![allow(dead_code)]

use action::*;
use battle::*;
mod action;
mod battle;
mod entity;
mod skills;

//use crate::skills::*;

fn main() {

        // Generate a random battle
        let mut battle = Battle::new_random();

        // Display the initial teams
        println!("=== BATTLE START ===");
        println!("Left Team:");
        for entity in &battle._left_team {
            println!("{entity}");
        }

        println!("Right Team:");
        for entity in &battle._right_team {
            println!("{entity}");
        }

        // Create a test action
        let action = Action::new(
            EntityID {
                team: Team::Left,
                index: 0,
            },
            1, // Skill index
            EntityID {
                team: Team::Right,
                index: 0,
            },
        );

        // Add the action to the queue
        battle.add_action(action);

        // Resolve all queued actions
        battle.resolve_actions();

        // Display the result
        println!("\n=== AFTER ACTION ===");
        println!("Right Team:");
        for entity in &battle._right_team {
            println!("{entity}");
        }
    
}
