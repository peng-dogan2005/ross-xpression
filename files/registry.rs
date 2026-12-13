//! Windows registry read helpers for Ross Xpression.

pub const APP_KEY: &str = "Software\\Ross\\Ross Xpression";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ross Xpression";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ross Xpression") },
        RegValue { name: "Version",     value: String::from("v2.0.25") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ross Xpression") },
        RegValue { name: "Publisher",       value: String::from("Ross") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ross Xpression\\uninstall.exe\"") },
    ]
}
