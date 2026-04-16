use serde::{Serialize, Deserialize};
use sysinfo::System;

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct MemoryStats {
    pub used_gb: f32,
    pub available_gb: f32,
    pub total_gb: f32,
    pub speed_mhz: u32,
    pub dram_voltage_v: f32,
}

pub fn get_memory_stats(sys: &System) -> MemoryStats {
    let total = sys.total_memory() as f32 / 1_073_741_824.0;
    let used = sys.used_memory() as f32 / 1_073_741_824.0;
    let available = sys.available_memory() as f32 / 1_073_741_824.0;

    MemoryStats {
        total_gb: total,
        used_gb: used,
        available_gb: available,
        speed_mhz: 0, // Fallback, populated by sidecar if available
        dram_voltage_v: 0.0,
    }
}
