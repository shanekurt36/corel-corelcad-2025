//! Windows registry read helpers for Corel Corelcad 2025.

pub const APP_KEY: &str = "Software\\Corel\\Corel Corelcad 2025";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Corel Corelcad 2025";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Corel Corelcad 2025") },
        RegValue { name: "Version",     value: String::from("v2.2.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Corel Corelcad 2025") },
        RegValue { name: "Publisher",       value: String::from("Corel") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Corel Corelcad 2025\\uninstall.exe\"") },
    ]
}
