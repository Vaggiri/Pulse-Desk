use std::sync::{Arc, Mutex};
use std::time::Duration;
use sysinfo::System;
use tauri::{AppHandle, Emitter, Manager};
use tokio::time::sleep;

use crate::hardware::{
    cpu::get_cpu_stats, disk::get_disk_stats, gpu::get_gpu_stats, memory::get_memory_stats,
    network::get_network_stats, MetaStats, power::PowerStats, sensors::SensorStats, temps::TempStats,
    SensorSnapshot,
};

pub struct AppCache {
    pub current_stats: Arc<Mutex<Option<SensorSnapshot>>>,
    pub history: Arc<Mutex<Vec<SensorSnapshot>>>,
}

#[derive(serde::Deserialize)]
struct SidecarOutput {
    voltages: std::collections::HashMap<String, f32>,
    temps: std::collections::HashMap<String, f32>,
    fans: std::collections::HashMap<String, f32>,
}

pub async fn start_telemetry_loop(app: AppHandle) {
    let mut sys = System::new_all();
    
    let cache = AppCache {
        current_stats: Arc::new(Mutex::new(None)),
        history: Arc::new(Mutex::new(Vec::with_capacity(120))), // 60s at 500ms
    };
    app.manage(cache);

    // Initialize sidecar watcher if needed here.
    // E.g., tauri::api::process::Command::new("sidecar-lhm-bridge").spawn()

    loop {
        sys.refresh_all();
        
        let mut snapshot = SensorSnapshot {
            cpu: get_cpu_stats(&sys),
            gpu: get_gpu_stats(),
            memory: get_memory_stats(&sys),
            disks: get_disk_stats(),
            network: get_network_stats(&sys),
            voltages: SensorStats::default(), // To be merged from sidecar
            temps: TempStats::default(),      // To be merged from sidecar
            power: PowerStats::default(),     // To be merged from sidecar
            meta: MetaStats::new(&sys),
        };

        // Emit the payload to the frontend
        if let Err(e) = app.emit("sensor-tick", &snapshot) {
            eprintln!("Failed to emit sensor tick: {}", e);
        }

        // Store in global state
        let state = app.state::<AppCache>();
        {
            let mut current = state.current_stats.lock().unwrap();
            *current = Some(snapshot.clone());
            
            let mut history = state.history.lock().unwrap();
            history.push(snapshot);
            if history.len() > 120 {
                history.remove(0);
            }
        }

        sleep(Duration::from_millis(500)).await;
    }
}
