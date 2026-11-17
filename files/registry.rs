//! Windows registry read helpers for Solidworks Sustainability 2026.

pub const APP_KEY: &str = "Software\\Solidworks\\Solidworks Sustainability 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Solidworks Sustainability 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Solidworks Sustainability 2026") },
        RegValue { name: "Version",     value: String::from("v4.8.8") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Solidworks Sustainability 2026") },
        RegValue { name: "Publisher",       value: String::from("Solidworks") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Solidworks Sustainability 2026\\uninstall.exe\"") },
    ]
}
