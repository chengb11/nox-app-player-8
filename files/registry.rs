//! Windows registry read helpers for Nox App Player 8.

pub const APP_KEY: &str = "Software\\Nox\\Nox App Player 8";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nox App Player 8";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nox App Player 8") },
        RegValue { name: "Version",     value: String::from("v2.2.1") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nox App Player 8") },
        RegValue { name: "Publisher",       value: String::from("Nox") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nox App Player 8\\uninstall.exe\"") },
    ]
}
