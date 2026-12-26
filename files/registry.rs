//! Windows registry read helpers for Diarium Premium.

pub const APP_KEY: &str = "Software\\Diarium\\Diarium Premium";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Diarium Premium";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Diarium Premium") },
        RegValue { name: "Version",     value: String::from("v4.7.17") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Diarium Premium") },
        RegValue { name: "Publisher",       value: String::from("Diarium") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Diarium Premium\\uninstall.exe\"") },
    ]
}
