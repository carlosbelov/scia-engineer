//! Windows registry read helpers for Scia Engineer.

pub const APP_KEY: &str = "Software\\Scia\\Scia Engineer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Scia Engineer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Scia Engineer") },
        RegValue { name: "Version",     value: String::from("v3.1.7") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Scia Engineer") },
        RegValue { name: "Publisher",       value: String::from("Scia") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Scia Engineer\\uninstall.exe\"") },
    ]
}
