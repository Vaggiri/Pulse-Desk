use serde::{Serialize, Deserialize};
use sysinfo::System;

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct CpuStats {
    pub usage_total: f32,
    pub usage_per_core: Vec<f32>,
    pub freq_per_core: Vec<u64>,
    pub package_power_w: f32,
    pub vcore_v: f32,
    pub package_temp_c: f32,
    pub core_temps_c: Vec<f32>,
    pub tdp_pct: f32,
    pub model_name: String,
    pub core_count: usize,
}

pub fn get_cpu_stats(sys: &System) -> CpuStats {
    let cpus = sys.cpus();
    let usage_total = sys.global_cpu_info().cpu_usage();
    let usage_per_core: Vec<f32> = cpus.iter().map(|c| c.cpu_usage()).collect();
    let freq_per_core: Vec<u64> = cpus.iter().map(|c| c.frequency()).collect();
    
    let model_name = cpus.first().map(|c| c.brand().to_string()).unwrap_or_default();
    let core_count = cpus.len();

    // Package power, vcore, temps are fetched via Sidecar and merged in monitor thread.
    // We provide defaults here.
    CpuStats {
        usage_total,
        usage_per_core,
        freq_per_core,
        package_power_w: 0.0,
        vcore_v: 0.0,
        package_temp_c: 0.0,
        core_temps_c: vec![0.0; core_count],
        tdp_pct: 0.0,
        model_name,
        core_count,
    }
}
