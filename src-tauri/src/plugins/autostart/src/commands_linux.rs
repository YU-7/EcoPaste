use tauri::command;
use std::fs;

// For Linux: use XDG autostart mechanism with desktop entry file
#[command]
pub async fn enable_autostart() -> Result<bool, String> {
    let app_executable = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .to_string_lossy()
        .to_string();
    
    let autostart_dir = dirs::config_dir()
        .ok_or("Could not get config directory")?
        .join("autostart");
    
    // Create autostart directory if it doesn't exist
    fs::create_dir_all(&autostart_dir)
        .map_err(|e| format!("Could not create autostart directory: {}", e))?;
    
    // Define autostart entry file name
    let autostart_file = autostart_dir.join("ecopaste-autostart.desktop");
    
    // Create autostart .desktop file content
    let desktop_entry_content = format!(
        "[Desktop Entry]\n\
        Type=Application\n\
        Name=EcoPaste Autostart\n\
        Exec={} --auto-start\n\
        Hidden=false\n\
        NoDisplay=false\n\
        X-GNOME-Autostart-enabled=true\n\
        ",
        app_executable
    );
    
    // Write the desktop entry file
    fs::write(&autostart_file, desktop_entry_content)
        .map_err(|e| format!("Could not write autostart file: {}", e))?;
    
    Ok(true)
}

#[command]    
pub async fn disable_autostart() -> Result<bool, String> {
    let autostart_dir = dirs::config_dir()
        .ok_or("Could not get config directory")?
        .join("autostart");
    
    let autostart_file = autostart_dir.join("ecopaste-autostart.desktop");
    
    // Remove autostart file if it exists
    if autostart_file.exists() {
        fs::remove_file(&autostart_file)
            .map_err(|e| format!("Could not remove autostart file: {}", e))?;
    }
    
    Ok(true)
}

#[command]
pub async fn is_autostart_enabled() -> Result<bool, String> {
    let autostart_dir = dirs::config_dir()
        .ok_or("Could not get config directory")?
        .join("autostart");
    
    let autostart_file = autostart_dir.join("ecopaste-autostart.desktop");
    
    // Check if the autostart file exists
    Ok(autostart_file.exists())
}