use tauri::State;
use crate::monitor::ticker::AppCache;
use crate::hardware::SensorSnapshot;

#[tauri::command]
pub fn get_history(cache: State<'_, AppCache>, _metric: String, seconds: usize) -> Vec<SensorSnapshot> {
    let history = cache.history.lock().unwrap();
    let num_points = std::cmp::min(history.len(), seconds * 2); // 500ms intervals = 2 points per sec
    let start_idx = history.len().saturating_sub(num_points);
    history[start_idx..].to_vec()
}
