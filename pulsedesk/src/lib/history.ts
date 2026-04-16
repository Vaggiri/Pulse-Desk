import { writable, get } from 'svelte/store';
import type { SensorSnapshot } from './tauri';

export const historyStore = writable<SensorSnapshot[]>([]);
const MAX_HISTORY = 120; // 60s at 500ms

export function appendHistory(snapshot: SensorSnapshot) {
    historyStore.update((history) => {
        const newHistory = [...history, snapshot];
        if (newHistory.length > MAX_HISTORY) {
            newHistory.shift();
        }
        return newHistory;
    });
}
