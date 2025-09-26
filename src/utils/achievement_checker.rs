use steamworks::Client;
use std::{ sync::mpsc, thread::spawn, thread::sleep, time::Duration };
use crate::utils::{ CONFIG, create_window };

pub fn check_achievements(client: &Client) {
    let achievement_list = &CONFIG.achievement_list;
    let achievement_msg = &CONFIG.messages.achievement;
    let (tx, rx) = mpsc::channel();

    for target_name in achievement_list {
        let client_clone = client.clone();
        let tx_clone = tx.clone();
        let target_name_clone = target_name.to_string();

        spawn(move || {
            let user_stats = client_clone.user_stats();
            let achievement_names = user_stats
                .get_achievement_names()
                .expect("GET achievement_names: failed");

            let found_achievement_name = achievement_names.iter().find(|&name| {
                let achievement = user_stats.achievement(name);
                achievement
                    .get_achievement_display_attribute("name")
                    .map_or(false, |ach_name| ach_name == target_name_clone)
            });

            let achievement_name = match found_achievement_name {
                Some(name) => name,
                None => {
                    let msg = &format!("{}{}", achievement_msg.not_found, target_name_clone);
                    create_window(msg).unwrap();
                    tx_clone.send(()).unwrap();
                    return;
                }
            };

            let achievement = user_stats.achievement(achievement_name);

            loop {
                match achievement.get() {
                    Ok(true) => {
                        let msg = &format!("{}{}", achievement_msg.unlock, achievement_name);
                        create_window(msg).unwrap();
                        break;
                    }
                    Ok(false) => {
                        println!("{}{}", achievement_msg.not_unlock, achievement_name);
                        sleep(Duration::from_secs(5));
                        client_clone.run_callbacks();
                    }
                    Err(e) => {
                        let msg = &format!(
                            "{}{}\n\n{:?}",
                            achievement_msg.not_check,
                            achievement_name,
                            e
                        );
                        create_window(msg).unwrap();
                        break;
                    }
                }
            }
            tx_clone.send(()).unwrap();
        });
    }

    for _ in achievement_list {
        rx.recv().unwrap();
    }
}
