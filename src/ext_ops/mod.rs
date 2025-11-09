use crate::utils::{self, AsStrErr};
use std::process::{self, Output};

/**
    Sets the wallpaper to the file specified by "abs_file_path".
    Set the "dark_mode" variable according to your system current state.
*/
pub fn set_wallpaper(abs_file_path: &String, dark_mode: bool) -> Result<Output, String> {
    let file_uri = format!("file://{}", abs_file_path);
    let dark_light = match dark_mode {
        true => "picture-uri-dark",
        false => "picture-uri",
    };
    process::Command::new("gsettings")
        .arg("set")
        .arg("org.gnome.desktop.background")
        .arg(dark_light)
        .arg(file_uri)
        .output()
        .as_str_err()
}
