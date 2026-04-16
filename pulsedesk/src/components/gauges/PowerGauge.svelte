<script lang="ts">
  export let value: number = 0; // current watts
  export let tdp: number = 100; // max watts
  export let label: string = "POWER";
  
  $: pct = Math.min(100, (value / tdp) * 100);
</script>

<div class="power-gauge">
  <div class="header">
    <span class="label">{label}</span>
    <span class="pct orbitron">{pct.toFixed(0)}% TDP</span>
  </div>
  <div class="value orbitron glow-text">{value.toFixed(1)} <span class="unit">W</span></div>
</div>

<style>
  .power-gauge {
    background: rgba(0,0,0,0.3);
    border: 1px solid var(--border-color);
    padding: 15px;
    border-radius: 8px;
    display: flex;
    flex-direction: column;
    align-items: center;
  }
  .header {
    width: 100%;
    display: flex;
    justify-content: space-between;
    font-size: 11px;
    color: var(--text-muted);
    margin-bottom: 10px;
  }
  .value {
    font-size: 28px;
    font-weight: 900;
  }
  .glow-text {
    color: var(--accent-glow);
    text-shadow: 0 0 10px var(--accent-glow);
  }
  .unit {
    font-size: 14px;
    color: var(--text-muted);
    text-shadow: none;
  }
</style>
