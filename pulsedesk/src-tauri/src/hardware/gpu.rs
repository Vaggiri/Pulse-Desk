use serde::{Serialize, Deserialize};
use nvml_wrapper::Nvml;
use std::sync::Mutex;
use lazy_static::lazy_static;

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct GpuStats {
    pub utilization_pct: u32,
    pub mem_utilization_pct: u32,
    pub core_clock_mhz: u32,
    pub mem_clock_mhz: u32,
    pub vram_used_mb: u64,
    pub vram_total_mb: u64,
    pub temp_c: u32,
    pub power_w: f32,
    pub power_limit_w: f32,
    pub voltage_mv: u32,
    pub fan_rpm: u32,
    pub fan_pct: u32,
    pub name: String,
    pub driver_version: String,
}

lazy_static! {
    static ref NVML: Mutex<Option<Nvml>> = Mutex::new(Nvml::init().ok());
}

pub fn get_gpu_stats() -> GpuStats {
    let mut stats = GpuStats::default();
    let nvml_guard = NVML.lock().unwrap();
    
    if let Some(nvml) = nvml_guard.as_ref() {
        if let Ok(device) = nvml.device_by_index(0) {
            stats.name = device.name().unwrap_or_default();
            stats.driver_version = nvml.sys_driver_version().unwrap_or_default();
            
            if let Ok(util) = device.utilization_rates() {
                stats.utilization_pct = util.gpu;
                stats.mem_utilization_pct = util.memory;
            }
            if let Ok(mem) = device.memory_info() {
                stats.vram_used_mb = mem.used / 1_048_576;
                stats.vram_total_mb = mem.total / 1_048_576;
            }
            stats.temp_c = device.temperature(nvml_wrapper::enum_wrappers::device::TemperatureSensor::Gpu).unwrap_or(0);
            stats.power_w = (device.power_usage().unwrap_or(0) as f32) / 1000.0;
            stats.power_limit_w = (device.enforced_power_limit().unwrap_or(0) as f32) / 1000.0;
            stats.core_clock_mhz = device.clock_info(nvml_wrapper::enum_wrappers::device::Clock::Graphics).unwrap_or(0);
            stats.mem_clock_mhz = device.clock_info(nvml_wrapper::enum_wrappers::device::Clock::Memory).unwrap_or(0);
            stats.fan_pct = device.fan_speed(0).unwrap_or(0);
        }
    }
    stats
}
