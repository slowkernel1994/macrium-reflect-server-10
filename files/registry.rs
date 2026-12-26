//! Windows registry read helpers for Macrium Reflect Server 10.

pub const APP_KEY: &str = "Software\\Macrium\\Macrium Reflect Server 10";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Macrium Reflect Server 10";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Macrium Reflect Server 10") },
        RegValue { name: "Version",     value: String::from("v2.4.19") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Macrium Reflect Server 10") },
        RegValue { name: "Publisher",       value: String::from("Macrium") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Macrium Reflect Server 10\\uninstall.exe\"") },
    ]
}
