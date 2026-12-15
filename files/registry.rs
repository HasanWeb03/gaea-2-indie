//! Windows registry read helpers for Gaea 2 Indie.

pub const APP_KEY: &str = "Software\\Gaea\\Gaea 2 Indie";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Gaea 2 Indie";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Gaea 2 Indie") },
        RegValue { name: "Version",     value: String::from("v2.9.11") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Gaea 2 Indie") },
        RegValue { name: "Publisher",       value: String::from("Gaea") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Gaea 2 Indie\\uninstall.exe\"") },
    ]
}
