use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct PowerStats {
    pub cpu_package_w: f32,
    pub cpu_cores_w: f32,
    pub gpu_w: f32,
    pub system_estimated_w: f32,
}
