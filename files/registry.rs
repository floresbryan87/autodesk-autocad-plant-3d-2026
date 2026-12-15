//! Windows registry read helpers for Autodesk Autocad Plant 3D 2026.

pub const APP_KEY: &str = "Software\\Autodesk\\Autodesk Autocad Plant 3D 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Autodesk Autocad Plant 3D 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Autodesk Autocad Plant 3D 2026") },
        RegValue { name: "Version",     value: String::from("v2.8.18") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Autodesk Autocad Plant 3D 2026") },
        RegValue { name: "Publisher",       value: String::from("Autodesk") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Autodesk Autocad Plant 3D 2026\\uninstall.exe\"") },
    ]
}
