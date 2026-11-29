// Doney Tran
// 11/4/26
// CS423

// TODO: For feature, add coloring to terminal using either owo-colors or colored cargo crate. Look at Rust interface UI's for terminal.
#![allow(dead_code)]
mod battle;
mod entity;
mod skills;

//use crate::skills::*;

fn main() {
    let mut battle = battle::Battle::_new_random();
    
    battle.start();
}
