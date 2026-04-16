use serde::{Serialize, Deserialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct SensorStats {
    pub vcore: f32,
    pub soc: f32,
    pub dram: f32,
    pub v12: f32,
    pub v5: f32,
    pub v3_3: f32,
    pub vbat: f32,
    pub gpu_mv: f32,
    pub extras: HashMap<String, f32>,
}
