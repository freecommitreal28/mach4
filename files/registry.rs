//! Windows registry read helpers for Mach4.

pub const APP_KEY: &str = "Software\\Mach4\\Mach4";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mach4";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mach4") },
        RegValue { name: "Version",     value: String::from("v2.6.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mach4") },
        RegValue { name: "Publisher",       value: String::from("Mach4") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mach4\\uninstall.exe\"") },
    ]
}
