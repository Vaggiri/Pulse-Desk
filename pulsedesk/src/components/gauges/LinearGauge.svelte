<script lang="ts">
  export let value: number = 0;
  export let max: number = 100;
  export let label: string = "";
  
  $: percentage = Math.min(100, Math.max(0, (value / max) * 100));
  $: color = percentage < 60 ? 'var(--accent-glow)' 
           : percentage < 80 ? 'var(--warn-amber)' 
           : 'var(--alert-red)';
</script>

<div class="linear-gauge">
  <div class="header">
    <span class="label">{label}</span>
    <span class="value orbitron" style="color: {color}">{Math.round(value)}%</span>
  </div>
  <div class="track">
    <div class="bar" style="width: {percentage}%; background-color: {color}; box-shadow: 0 0 8px {color};"></div>
  </div>
</div>

<style>
  .linear-gauge {
    margin-bottom: 15px;
  }
  .header {
    display: flex;
    justify-content: space-between;
    margin-bottom: 5px;
    font-size: 12px;
  }
  .label {
    color: var(--text-muted);
  }
  .value {
    font-weight: 700;
  }
  .track {
    height: 8px;
    background: rgba(0, 0, 0, 0.5);
    border-radius: 4px;
    overflow: hidden;
  }
  .bar {
    height: 100%;
    border-radius: 4px;
    transition: width 0.3s ease, background-color 0.3s ease;
  }
</style>
