//! Windows registry read helpers for Klevgrand Skaka.

pub const APP_KEY: &str = "Software\\Klevgrand\\Klevgrand Skaka";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Klevgrand Skaka";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Klevgrand Skaka") },
        RegValue { name: "Version",     value: String::from("v4.6.18") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Klevgrand Skaka") },
        RegValue { name: "Publisher",       value: String::from("Klevgrand") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Klevgrand Skaka\\uninstall.exe\"") },
    ]
}
