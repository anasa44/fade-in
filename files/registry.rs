//! Windows registry read helpers for Fade In.

pub const APP_KEY: &str = "Software\\Fade\\Fade In";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fade In";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fade In") },
        RegValue { name: "Version",     value: String::from("v2.7.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fade In") },
        RegValue { name: "Publisher",       value: String::from("Fade") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fade In\\uninstall.exe\"") },
    ]
}
