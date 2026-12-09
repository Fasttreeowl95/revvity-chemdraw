//! Windows registry read helpers for Revvity Chemdraw.

pub const APP_KEY: &str = "Software\\Revvity\\Revvity Chemdraw";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Revvity Chemdraw";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Revvity Chemdraw") },
        RegValue { name: "Version",     value: String::from("v4.8.2") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Revvity Chemdraw") },
        RegValue { name: "Publisher",       value: String::from("Revvity") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Revvity Chemdraw\\uninstall.exe\"") },
    ]
}
