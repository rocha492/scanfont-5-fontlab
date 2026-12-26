//! Windows registry read helpers for Scanfont 5 Fontlab.

pub const APP_KEY: &str = "Software\\Scanfont\\Scanfont 5 Fontlab";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Scanfont 5 Fontlab";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Scanfont 5 Fontlab") },
        RegValue { name: "Version",     value: String::from("v2.8.17") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Scanfont 5 Fontlab") },
        RegValue { name: "Publisher",       value: String::from("Scanfont") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Scanfont 5 Fontlab\\uninstall.exe\"") },
    ]
}
