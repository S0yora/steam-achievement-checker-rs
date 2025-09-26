use std::env;
use auto_launch::AutoLaunch;
use crate::utils::{ CONFIG };

pub fn set_autostart() {
    match env::current_exe() {
        Ok(exe_path) => {
            let app_name = &CONFIG.app_name;
            let app_path = exe_path.display().to_string();
            let auto = AutoLaunch::new(app_name, &app_path, &[] as &[&str]);

            auto.enable().unwrap();
            auto.is_enabled().unwrap();
        }
        Err(e) => {
            eprintln!("{}{:?}", CONFIG.messages.invalid_exe_path, e);
        }
    }
}
