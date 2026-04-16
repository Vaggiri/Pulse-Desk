<script lang="ts">
  export let activeTab: string;

  const tabs = [
    { id: 'overview', icon: '◱', label: 'Overview' },
    { id: 'cpu', icon: '▦', label: 'CPU' },
    { id: 'gpu', icon: '▤', label: 'GPU' },
    { id: 'memory', icon: '▧', label: 'Memory' },
    { id: 'disk', icon: '◧', label: 'Disk' },
    { id: 'network', icon: '⇄', label: 'Network' },
    { id: 'sensors', icon: '⚡', label: 'Sensors' }
  ];
</script>

<aside class="sidebar">
  <div class="logo">
    <div class="pulse"></div>
    <span class="orbitron">PULSE</span>
  </div>
  <nav>
    {#each tabs as tab}
      <button 
        class:active={activeTab === tab.id} 
        on:click={() => activeTab = tab.id}
      >
        <span class="icon">{tab.icon}</span>
        <span class="label">{tab.label}</span>
      </button>
    {/each}
  </nav>
</aside>

<style>
  .sidebar {
    width: 220px;
    background: rgba(10, 12, 16, 0.95);
    border-right: 1px solid var(--border-color);
    display: flex;
    flex-direction: column;
    padding-top: 20px;
    z-index: 10;
  }
  .logo {
    display: flex;
    align-items: center;
    padding: 0 20px 30px;
    font-size: 20px;
    font-weight: 900;
    color: var(--accent-glow);
    text-shadow: 0 0 10px var(--accent-glow);
  }
  .pulse {
    width: 10px;
    height: 10px;
    background: var(--accent-glow);
    border-radius: 50%;
    margin-right: 10px;
    animation: animate-pulse 2s infinite;
  }
  @keyframes animate-pulse {
    0% { box-shadow: 0 0 0 0 rgba(0, 245, 255, 0.7); }
    70% { box-shadow: 0 0 0 10px rgba(0, 245, 255, 0); }
    100% { box-shadow: 0 0 0 0 rgba(0, 245, 255, 0); }
  }
  button {
    display: flex;
    align-items: center;
    width: 100%;
    padding: 15px 20px;
    background: transparent;
    border: none;
    color: var(--text-muted);
    font-size: 14px;
    text-align: left;
    cursor: pointer;
    transition: all 0.3s ease;
  }
  button:hover {
    color: var(--text-main);
    background: rgba(255, 255, 255, 0.05);
  }
  button.active {
    color: var(--accent-glow);
    background: linear-gradient(90deg, rgba(0,245,255,0.1) 0%, transparent 100%);
    border-left: 3px solid var(--accent-glow);
  }
  .icon {
    font-size: 18px;
    margin-right: 15px;
    width: 20px;
    text-align: center;
  }
</style>
