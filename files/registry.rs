//! Windows registry read helpers for Vmix.

pub const APP_KEY: &str = "Software\\Vmix\\Vmix";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vmix";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vmix") },
        RegValue { name: "Version",     value: String::from("v3.4.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vmix") },
        RegValue { name: "Publisher",       value: String::from("Vmix") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vmix\\uninstall.exe\"") },
    ]
}
