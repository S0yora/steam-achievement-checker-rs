#![windows_subsystem = "windows"]

mod utils;
mod run_final;

use utils::{ steam_init, set_autostart, check_achievements };
use run_final::run_final;

#[macro_use]
extern crate litcrypt;

use_litcrypt!("5784a572-7dae-49a3-ba40-67063a7a2f47");

fn main() {
    let client = steam_init();
    set_autostart();
    check_achievements(&client);
    run_final();
}
