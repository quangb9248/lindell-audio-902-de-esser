//! Windows registry read helpers for Lindell Audio 902 De Esser.

pub const APP_KEY: &str = "Software\\Lindell\\Lindell Audio 902 De Esser";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Lindell Audio 902 De Esser";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Lindell Audio 902 De Esser") },
        RegValue { name: "Version",     value: String::from("v1.3.5") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Lindell Audio 902 De Esser") },
        RegValue { name: "Publisher",       value: String::from("Lindell") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Lindell Audio 902 De Esser\\uninstall.exe\"") },
    ]
}
