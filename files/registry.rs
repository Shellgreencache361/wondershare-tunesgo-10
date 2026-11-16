//! Windows registry read helpers for Wondershare Tunesgo 10.

pub const APP_KEY: &str = "Software\\Wondershare\\Wondershare Tunesgo 10";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Wondershare Tunesgo 10";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Wondershare Tunesgo 10") },
        RegValue { name: "Version",     value: String::from("v2.0.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Wondershare Tunesgo 10") },
        RegValue { name: "Publisher",       value: String::from("Wondershare") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Wondershare Tunesgo 10\\uninstall.exe\"") },
    ]
}
