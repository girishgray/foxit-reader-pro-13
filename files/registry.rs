//! Windows registry read helpers for Foxit Reader Pro 13.

pub const APP_KEY: &str = "Software\\Foxit\\Foxit Reader Pro 13";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Foxit Reader Pro 13";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Foxit Reader Pro 13") },
        RegValue { name: "Version",     value: String::from("v2.5.19") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Foxit Reader Pro 13") },
        RegValue { name: "Publisher",       value: String::from("Foxit") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Foxit Reader Pro 13\\uninstall.exe\"") },
    ]
}
