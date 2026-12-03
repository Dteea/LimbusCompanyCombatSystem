#[path = "../ui.rs"]
mod ui;

#[path = "../action.rs"]
mod action;

fn main() {
    let _ = ui::Ui::display_menu();
}
