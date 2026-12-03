// Doney Tran
// 11/4/26
// CS423

// TODO: For feature, add coloring to terminal using either owo-colors or colored cargo crate. Look at Rust interface UI's for terminal.
#![allow(dead_code)]


mod action;
mod battle;
mod entity;
mod skills;
mod ui;

//use crate::skills::*;

fn main() {

}


#[test]
fn random_battle() {
    use battle::*;
        // Generate a random battle
    let mut battle = Battle::new_random();
    loop {
        /* 
        thread::sleep(Duration::from_millis(500));
        println!("TEAM 1");
        for team in &battle._left_team {
            println!("{}", team)
        }

        println!("TEAM 2");
        for team in &battle._right_team {
            println!("{}", team)
        }
        */
        battle.generate_actions();
        battle.resolve_actions();

        
        if let Some(winner) = battle.check_victory() {
            println!("TEAM 1");
            for team in &battle._left_team {
                println!("{}", team)
            }

            println!("TEAM 2");
            for team in &battle._right_team {
                println!("{}", team)
            }
            println!("{winner:?} team wins!");
            break;
        }
        battle.turn_count += 1;
    }
    assert_ne!(battle.check_victory(), None);
}