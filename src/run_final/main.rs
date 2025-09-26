use crate::utils;
use utils::{ create_window::create_window };

pub fn run_final() {
    let steam_keys: Vec<String> = vec![
        lc!("AAAA-BBBB-CCCC-DDDD-EEEEE"),
        lc!("FFFF-GGGG-HHHH-IIII-JJJJ"),
        lc!("KKKK-LLLL-MMMM-NNNN-OOOO")
    ];
    let keys_string = steam_keys.join("\n");

    let check_success =
        &format!("The achievements check is completed.\n\nThe steam keys:\n{}", keys_string);

    create_window(check_success).unwrap();
}
