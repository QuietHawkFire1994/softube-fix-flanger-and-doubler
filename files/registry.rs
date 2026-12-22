//! Windows registry read helpers for Softube Fix Flanger And Doubler.

pub const APP_KEY: &str = "Software\\Softube\\Softube Fix Flanger And Doubler";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Softube Fix Flanger And Doubler";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Softube Fix Flanger And Doubler") },
        RegValue { name: "Version",     value: String::from("v4.2.26") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Softube Fix Flanger And Doubler") },
        RegValue { name: "Publisher",       value: String::from("Softube") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Softube Fix Flanger And Doubler\\uninstall.exe\"") },
    ]
}
