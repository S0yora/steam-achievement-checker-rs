use steamworks::{ Client, AppId, restart_app_if_necessary };
use std::{ thread::sleep, time::Duration };
use crate::utils::{ CONFIG };

pub fn steam_init() -> Client {
    let game_id = AppId(CONFIG.game_id);
    let steam_init_msg = &CONFIG.messages.steam_init;

    loop {
        restart_app_if_necessary(game_id);
        match Client::init_app(game_id) {
            Ok(client) => {
                println!("{}", steam_init_msg.success);
                break client;
            }
            Err(e) => {
                println!("{}{:?}", steam_init_msg.error, e);
                sleep(Duration::from_secs(10));
            }
        }
    }
}
