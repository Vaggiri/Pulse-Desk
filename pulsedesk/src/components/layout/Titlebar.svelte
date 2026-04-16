<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window';
  const appWindow = getCurrentWindow();
</script>

<div data-tauri-drag-region class="titlebar">
  <div class="drag-region" data-tauri-drag-region></div>
  <div class="window-controls">
    <button on:click={() => appWindow.minimize()} class="min">_</button>
    <button on:click={() => appWindow.toggleMaximize()} class="max">□</button>
    <button on:click={() => appWindow.close()} class="close">×</button>
  </div>
</div>

<style>
  .titlebar {
    height: 30px;
    background: var(--bg-color);
    display: flex;
    justify-content: flex-end;
    align-items: center;
    border-bottom: 1px solid var(--border-color);
    -webkit-user-select: none;
  }
  .drag-region {
    flex: 1;
    height: 100%;
  }
  .window-controls {
    display: flex;
    height: 100%;
  }
  button {
    background: transparent;
    border: none;
    color: var(--text-muted);
    width: 40px;
    height: 100%;
    cursor: pointer;
    transition: background 0.2s;
  }
  button:hover {
    background: rgba(255,255,255,0.1);
    color: var(--text-main);
  }
  .close:hover {
    background: #e81123;
  }
</style>
