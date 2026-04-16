import { writable } from 'svelte/store';
import type { SensorSnapshot } from './tauri';

export const sensorSnapshot = writable<SensorSnapshot | null>(null);
export const alertsCount = writable<number>(0);
