//! Windows registry read helpers for Quadspinner Gaea.

pub const APP_KEY: &str = "Software\\Quadspinner\\Quadspinner Gaea";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Quadspinner Gaea";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Quadspinner Gaea") },
        RegValue { name: "Version",     value: String::from("v4.6.6") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Quadspinner Gaea") },
        RegValue { name: "Publisher",       value: String::from("Quadspinner") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Quadspinner Gaea\\uninstall.exe\"") },
    ]
}
