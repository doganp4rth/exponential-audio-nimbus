//! Windows registry read helpers for Exponential Audio Nimbus.

pub const APP_KEY: &str = "Software\\Exponential\\Exponential Audio Nimbus";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Exponential Audio Nimbus";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Exponential Audio Nimbus") },
        RegValue { name: "Version",     value: String::from("v2.4.12") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Exponential Audio Nimbus") },
        RegValue { name: "Publisher",       value: String::from("Exponential") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Exponential Audio Nimbus\\uninstall.exe\"") },
    ]
}
