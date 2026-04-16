import { writable } from 'svelte/store';

export const themes = {
    'cyan': { accent: '#00f5ff', bg: '#0d1117', panel: 'rgba(22, 27, 34, 0.8)' },
    'toxic': { accent: '#39ff14', bg: '#000000', panel: 'rgba(0, 20, 0, 0.8)' },
    'solar': { accent: '#ff8c00', bg: '#1a1814', panel: 'rgba(30, 25, 20, 0.8)' },
    'ghost': { accent: '#ffffff', bg: '#111111', panel: 'rgba(40, 40, 40, 0.8)' },
    'blood': { accent: '#dc143c', bg: '#1a0505', panel: 'rgba(30, 10, 10, 0.8)' }
};

export const currentTheme = writable<string>('cyan');

export function initTheme() {
    currentTheme.subscribe(themeName => {
        const theme = themes[themeName as keyof typeof themes];
        if (theme) {
            document.documentElement.style.setProperty('--accent-glow', theme.accent);
            document.documentElement.style.setProperty('--bg-color', theme.bg);
            document.documentElement.style.setProperty('--panel-bg', theme.panel);
        }
    });
}
