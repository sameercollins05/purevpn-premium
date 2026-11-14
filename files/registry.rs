//! Windows registry read helpers for Purevpn Premium.

pub const APP_KEY: &str = "Software\\Purevpn\\Purevpn Premium";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Purevpn Premium";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Purevpn Premium") },
        RegValue { name: "Version",     value: String::from("v3.4.6") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Purevpn Premium") },
        RegValue { name: "Publisher",       value: String::from("Purevpn") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Purevpn Premium\\uninstall.exe\"") },
    ]
}
