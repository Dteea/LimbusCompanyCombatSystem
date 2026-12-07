// Doney Tran
// 11/4/26
// CS423

// TODO: For feature, add coloring to terminal using either owo-colors or colored cargo crate. Look at Rust interface UI's for terminal.

use crate::ui::Ui;

mod action;
mod battle;
mod entity;
mod skills;
mod ui;

fn main() {
    Ui::display_menu();
}

#[test]
fn random_battle() {
    use battle::*;
    // Generate a random battle
    let mut battle = Battle::new_random();
    loop {
        // Changed battle generation to only generated for the enemy the player will be fighting, Right team in this case should always win.
        battle.generate_actions();
        battle.resolve_actions();
        battle.actions.clear();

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
