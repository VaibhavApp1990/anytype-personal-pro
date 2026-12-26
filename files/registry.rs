//! Windows registry read helpers for Anytype Personal Pro.

pub const APP_KEY: &str = "Software\\Anytype\\Anytype Personal Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Anytype Personal Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Anytype Personal Pro") },
        RegValue { name: "Version",     value: String::from("v2.2.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Anytype Personal Pro") },
        RegValue { name: "Publisher",       value: String::from("Anytype") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Anytype Personal Pro\\uninstall.exe\"") },
    ]
}
