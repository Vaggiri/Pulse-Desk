use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct TempStats {
    pub cpu_package: f32,
    pub gpu_core: f32,
    pub motherboard: f32,
    pub nvme: Vec<f32>,
    pub vrm: f32,
}
