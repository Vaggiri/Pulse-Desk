<script lang="ts">
  export let title: string = "Metric";
  export let value: string | number = "0";
  export let unit: string = "";
  export let icon: string = "";
  export let trend: string = ""; // "up" | "down" | "stable"
  export let accent: string = "var(--accent-glow)";
</script>

<div class="metric-card">
  <div class="header">
    <div class="title">
      {#if icon}<span class="icon">{icon}</span>{/if}
      {title}
    </div>
    {#if trend}
      <div class="trend {trend}">
        {trend === 'up' ? '↗' : trend === 'down' ? '↘' : '→'}
      </div>
    {/if}
  </div>
  <div class="body">
    <div class="value orbitron glow-text" style="--card-accent: {accent}">
      {value}<span class="unit">{unit}</span>
    </div>
  </div>
  <div class="graph-slot">
    <slot></slot>
  </div>
</div>

<style>
  .metric-card {
    background: rgba(0,0,0,0.4);
    border: 1px solid var(--border-color);
    border-radius: 8px;
    padding: 15px;
    display: flex;
    flex-direction: column;
    min-width: 150px;
    position: relative;
    overflow: hidden;
  }
  .header {
    display: flex;
    justify-content: space-between;
    color: var(--text-muted);
    font-size: 12px;
    margin-bottom: 10px;
  }
  .icon {
    margin-right: 5px;
  }
  .trend.up { color: var(--alert-red); }
  .trend.down { color: #00ffaa; }
  
  .value {
    font-size: 28px;
    font-weight: 700;
    color: var(--text-main);
  }
  .glow-text {
    text-shadow: 0 0 10px var(--card-accent);
  }
  .unit {
    font-size: 14px;
    color: var(--text-muted);
    margin-left: 5px;
    text-shadow: none;
  }
  .graph-slot {
    margin-top: auto;
    height: 40px;
  }
</style>
