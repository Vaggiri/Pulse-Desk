use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct NetworkStats {
    pub name: String,
    pub upload_mbps: f32,
    pub download_mbps: f32,
    pub total_sent_gb: f32,
    pub total_recv_gb: f32,
}

pub fn get_network_stats(sys: &sysinfo::System) -> Vec<NetworkStats> {
    use sysinfo::Networks;
    let networks = Networks::new_with_refreshed_list();
    
    let mut stats = Vec::new();
    for (name, data) in networks.iter() {
        stats.push(NetworkStats {
            name: name.clone(),
            upload_mbps: data.transmitted() as f32 * 8.0 / 1_000_000.0,
            download_mbps: data.received() as f32 * 8.0 / 1_000_000.0,
            total_sent_gb: data.total_transmitted() as f32 / 1_000_000_000.0,
            total_recv_gb: data.total_received() as f32 / 1_000_000_000.0,
        });
    }
    stats
}
