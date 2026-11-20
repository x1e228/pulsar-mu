//! Windows registry read helpers for Pulsar Mu.

pub const APP_KEY: &str = "Software\\Pulsar\\Pulsar Mu";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pulsar Mu";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pulsar Mu") },
        RegValue { name: "Version",     value: String::from("v4.6.20") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pulsar Mu") },
        RegValue { name: "Publisher",       value: String::from("Pulsar") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pulsar Mu\\uninstall.exe\"") },
    ]
}
