//! Windows registry read helpers for Photorec Testdisk Portable 7 3.

pub const APP_KEY: &str = "Software\\Photorec\\Photorec Testdisk Portable 7 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Photorec Testdisk Portable 7 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Photorec Testdisk Portable 7 3") },
        RegValue { name: "Version",     value: String::from("v4.5.13") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Photorec Testdisk Portable 7 3") },
        RegValue { name: "Publisher",       value: String::from("Photorec") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Photorec Testdisk Portable 7 3\\uninstall.exe\"") },
    ]
}
