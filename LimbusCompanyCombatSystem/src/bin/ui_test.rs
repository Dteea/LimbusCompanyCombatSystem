#[path = "../ui.rs"]
mod ui;

#[path = "../action.rs"]
mod action;

#[path = "../battle.rs"]
mod battle;

#[path = "../entity.rs"]
mod entity;

#[path = "../skills.rs"]
mod skills;

fn main() {
    let _ = ui::Ui::display_menu();
}
