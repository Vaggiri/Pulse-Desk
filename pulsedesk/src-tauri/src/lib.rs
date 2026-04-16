pub mod commands;
pub mod hardware;
pub mod monitor;

use tauri::{tray::TrayIconBuilder, Manager};
use monitor::ticker::start_telemetry_loop;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle().clone();
            
            // Generate the tray icon dynamically or use the configured one
            let _tray = TrayIconBuilder::new()
                .tooltip("PulseDesk Component Monitor")
                .on_tray_icon_event(|tray, event| {
                    tauri::tray::TrayIconEvent::Click { .. } => {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                })
                .build(app)?;

            // Start the hardware polling background thread
            tauri::async_runtime::spawn(async move {
                start_telemetry_loop(handle).await;
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::snapshot::get_full_snapshot,
            commands::history::get_history,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
