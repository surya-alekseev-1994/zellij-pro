//! Windows registry read helpers for Zellij Pro.

pub const APP_KEY: &str = "Software\\Zellij\\Zellij Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Zellij Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Zellij Pro") },
        RegValue { name: "Version",     value: String::from("v1.4.11") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Zellij Pro") },
        RegValue { name: "Publisher",       value: String::from("Zellij") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Zellij Pro\\uninstall.exe\"") },
    ]
}
