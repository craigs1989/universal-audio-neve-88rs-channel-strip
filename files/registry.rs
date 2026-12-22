//! Windows registry read helpers for Universal Audio Neve 88Rs Channel Strip.

pub const APP_KEY: &str = "Software\\Universal\\Universal Audio Neve 88Rs Channel Strip";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Universal Audio Neve 88Rs Channel Strip";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Universal Audio Neve 88Rs Channel Strip") },
        RegValue { name: "Version",     value: String::from("v2.1.12") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Universal Audio Neve 88Rs Channel Strip") },
        RegValue { name: "Publisher",       value: String::from("Universal") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Universal Audio Neve 88Rs Channel Strip\\uninstall.exe\"") },
    ]
}
