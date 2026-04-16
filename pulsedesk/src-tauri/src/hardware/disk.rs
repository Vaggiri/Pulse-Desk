use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct DiskStats {
    pub name: String,
    pub read_mbps: f32,
    pub write_mbps: f32,
    pub temp_c: f32,
    pub health_pct: f32,
    pub model: String,
    pub kind: String,
}

pub fn get_disk_stats() -> Vec<DiskStats> {
    // Disk info fetched iteratively. System object from sysinfo can provide some,
    // but WMI / Sidecar is better for temps and health out of the box in Windows.
    // For now, generating a placeholder structure that can be populated.
    vec![]
}
