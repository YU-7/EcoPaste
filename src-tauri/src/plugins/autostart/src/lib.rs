use tauri::{
    generate_handler,
    plugin::{Builder, TauriPlugin},
    Runtime,
};

#[cfg(target_os = "linux")]
mod commands_linux;
#[cfg(not(target_os = "linux"))]
mod commands_other;

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    let mut builder = Builder::new("eco-autostart");
    
    #[cfg(target_os = "linux")]
    {
        builder = builder.invoke_handler(generate_handler![
            commands_linux::enable_autostart,
            commands_linux::disable_autostart,
            commands_linux::is_autostart_enabled,
        ]);
    }
    
    #[cfg(not(target_os = "linux"))]
    {
        builder = builder.invoke_handler(generate_handler![
            commands_other::is_autostart,
            commands_other::enable_autostart,
            commands_other::disable_autostart,
        ]);
    }

    builder.build()
}
