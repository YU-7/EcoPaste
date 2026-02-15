use std::env::args;
use tauri::command;

// 是否为自动启动
#[command]
pub async fn is_autostart() -> bool {
    let args: Vec<String> = args().collect();

    return args.contains(&"--auto-start".to_string());
}

#[command]
pub async fn enable_autostart() -> Result<bool, String> {
    // 非linux平台使用原始的autostart插件
    #[cfg(not(windows))]
    {
        Err("Platform not implemented. Use native solution.".to_string())
    }
    // Windows平台处理
    #[cfg(windows)]
    {
        // 使用 tauri-plugin-autostart 的启用逻辑
        use tauri_plugin_autostart::AutoLaunchBuilder;
        match AutoLaunchBuilder::new().build() {
            Ok(auto_launcher) => {
                match auto_launcher.enable() {
                    Ok(_) => Ok(true),
                    Err(e) => Err(format!("Failed to enable autostart: {}", e))
                }
            },
            Err(e) => Err(format!("Failed to initialize autostart: {}", e))
        }
    }
}

#[command]
pub async fn disable_autostart() -> Result<bool, String> {
    #[cfg(not(windows))]
    {
        Err("Platform not implemented. Use native solution.".to_string())
    }
    // Windows平台处理
    #[cfg(windows)]
    {
        // 使用 tauri-plugin-autostart 的禁用逻辑
        use tauri_plugin_autostart::AutoLaunchBuilder;
        match AutoLaunchBuilder::new().build() {
            Ok(auto_launcher) => {
                match auto_launcher.disable() {
                    Ok(_) => Ok(true),
                    Err(e) => Err(format!("Failed to disable autostart: {}", e))
                }
            },
            Err(e) => Err(format!("Failed to initialize autostart: {}", e))
        }
    }
}