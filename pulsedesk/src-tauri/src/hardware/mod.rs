pub mod cpu;
pub mod gpu;
pub mod memory;
pub mod disk;
pub mod network;
pub mod power;
pub mod sensors;
pub mod temps;

use serde::{Serialize, Deserialize};
use cpu::CpuStats;
use gpu::GpuStats;
use memory::MemoryStats;
use disk::DiskStats;
use network::NetworkStats;
use temps::TempStats;
use power::PowerStats;
use sensors::SensorStats;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SensorSnapshot {
    pub cpu: CpuStats,
    pub gpu: GpuStats,
    pub memory: MemoryStats,
    pub disks: Vec<DiskStats>,
    pub network: Vec<NetworkStats>,
    pub voltages: SensorStats,
    pub temps: TempStats,
    pub power: PowerStats,
    pub meta: MetaStats,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MetaStats {
    pub timestamp_ms: u64,
    pub uptime_seconds: u64,
    pub os_version: String,
    pub hostname: String,
}

impl MetaStats {
    pub fn new(sys: &sysinfo::System) -> Self {
        use sysinfo::System;
        Self {
            timestamp_ms: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64,
            uptime_seconds: System::uptime(),
            os_version: System::os_version().unwrap_or_else(|| "Unknown".to_string()),
            hostname: System::host_name().unwrap_or_else(|| "Unknown".to_string()),
        }
    }
}
