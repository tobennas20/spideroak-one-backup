//! Windows registry read helpers for Spideroak One Backup.

pub const APP_KEY: &str = "Software\\Spideroak\\Spideroak One Backup";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Spideroak One Backup";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Spideroak One Backup") },
        RegValue { name: "Version",     value: String::from("v2.8.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Spideroak One Backup") },
        RegValue { name: "Publisher",       value: String::from("Spideroak") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Spideroak One Backup\\uninstall.exe\"") },
    ]
}
