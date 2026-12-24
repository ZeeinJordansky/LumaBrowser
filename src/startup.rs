#[cfg(target_os = "windows")]
pub fn set_startup_enabled(enabled: bool) -> Result<(), String> {
    use winreg::{
        enums::{HKEY_CURRENT_USER, KEY_WRITE},
        RegKey,
    };

    let current_user = RegKey::predef(HKEY_CURRENT_USER);
    let path = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    let key = current_user
        .open_subkey_with_flags(path, KEY_WRITE)
        .or_else(|_| current_user.create_subkey(path).map(|(key, _)| key))
        .map_err(|error| error.to_string())?;

    if enabled {
        let executable = std::env::current_exe().map_err(|error| error.to_string())?;
        let command = format!("\"{}\"", executable.display());
        key.set_value("LumaBrowser", &command)
            .map_err(|error| error.to_string())
    } else {
        match key.delete_value("LumaBrowser") {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.to_string()),
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn set_startup_enabled(_enabled: bool) -> Result<(), String> {
    Err("Automatic startup is currently supported on Windows only.".to_owned())
}


#[cfg(target_os = "windows")]
pub fn is_startup_enabled() -> bool {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};

    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Run")
        .ok()
        .and_then(|key| key.get_value::<String, _>("LumaBrowser").ok())
        .map(|value| !value.trim().is_empty())
        .unwrap_or(false)
}

#[cfg(not(target_os = "windows"))]
pub fn is_startup_enabled() -> bool {
    false
}
