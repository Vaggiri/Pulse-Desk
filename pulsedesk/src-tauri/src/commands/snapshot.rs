use tauri::State;
use crate::hardware::SensorSnapshot;
use crate::monitor::ticker::AppCache;

#[tauri::command]
pub fn get_full_snapshot(cache: State<'_, AppCache>) -> Option<SensorSnapshot> {
    let stats = cache.current_stats.lock().unwrap();
    stats.clone()
}
