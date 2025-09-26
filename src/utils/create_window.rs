use std::{ io::Error };
use winapi::um::winuser::{ MessageBoxW, MB_OK };
use crate::utils::CONFIG;
use widestring::U16CString;

pub fn create_window(msg: &str) -> Result<i32, Error> {
    let caption = &CONFIG.app_name;

    let msg_wide = U16CString::from_str(msg).map_err(|_|
        Error::new(std::io::ErrorKind::InvalidData, "INVALID utf-8 in message")
    )?;
    let caption_wide = U16CString::from_str(caption).map_err(|_|
        Error::new(std::io::ErrorKind::InvalidData, "INVALID utf-8 in caption")
    )?;

    let ret = unsafe {
        MessageBoxW(std::ptr::null_mut(), msg_wide.as_ptr(), caption_wide.as_ptr(), MB_OK)
    };

    if ret == 0 {
        Err(Error::last_os_error())
    } else {
        Ok(ret)
    }
}
