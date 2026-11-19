//! Windows registry read helpers for Ample Sound Metal Ron.

pub const APP_KEY: &str = "Software\\Ample\\Ample Sound Metal Ron";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ample Sound Metal Ron";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ample Sound Metal Ron") },
        RegValue { name: "Version",     value: String::from("v4.0.6") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ample Sound Metal Ron") },
        RegValue { name: "Publisher",       value: String::from("Ample") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ample Sound Metal Ron\\uninstall.exe\"") },
    ]
}
