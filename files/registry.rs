//! Windows registry read helpers for Novation Components.

pub const APP_KEY: &str = "Software\\Novation\\Novation Components";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Novation Components";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Novation Components") },
        RegValue { name: "Version",     value: String::from("v4.3.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Novation Components") },
        RegValue { name: "Publisher",       value: String::from("Novation") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Novation Components\\uninstall.exe\"") },
    ]
}
