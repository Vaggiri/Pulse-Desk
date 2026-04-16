import { listen } from '@tauri-apps/api/event';
import { invoke } from '@tauri-apps/api/core';
import { sensorSnapshot } from './store';
import { appendHistory } from './history';

export interface SensorSnapshot {
    cpu: any;
    gpu: any;
    memory: any;
    disks: any[];
    network: any[];
    voltages: any;
    temps: any;
    power: any;
    meta: any;
}

export async function listenToTelemetry() {
    // Listen for the 500ms ticker events from Rust
    await listen<SensorSnapshot>('sensor-tick', (event) => {
        sensorSnapshot.set(event.payload);
        appendHistory(event.payload);
    });
}

export async function getFullSnapshot(): Promise<SensorSnapshot | null> {
    return await invoke('get_full_snapshot');
}

export async function fetchHistory(metric: string, seconds: number): Promise<SensorSnapshot[]> {
    return await invoke('get_history', { metric, seconds });
}
