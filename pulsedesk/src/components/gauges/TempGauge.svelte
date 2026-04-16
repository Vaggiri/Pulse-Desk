<script lang="ts">
  export let value: number = 0;
  export let label: string = "TEMP";
  
  $: percentage = Math.min(100, Math.max(0, (value / 100) * 100));
  $: color = value < 60 ? 'var(--accent-glow)' 
           : value < 85 ? 'var(--warn-amber)' 
           : 'var(--alert-red)';
</script>

<div class="temp-gauge">
  <div class="bulb-container">
    <div class="glass">
      <div class="liquid" style="height: {percentage}%; background: {color}; box-shadow: 0 0 10px {color};"></div>
    </div>
    <div class="bulb" style="background: {color}; box-shadow: 0 0 15px {color};"></div>
  </div>
  <div class="info">
    <div class="value orbitron">{(value).toFixed(1)}°C</div>
    <div class="label">{label}</div>
  </div>
</div>

<style>
  .temp-gauge {
    display: flex;
    align-items: center;
    gap: 15px;
    padding: 10px;
    background: rgba(0,0,0,0.2);
    border-radius: 8px;
  }
  .bulb-container {
    position: relative;
    width: 20px;
    height: 60px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: flex-end;
  }
  .glass {
    width: 6px;
    height: 45px;
    background: rgba(255,255,255,0.1);
    border-radius: 3px 3px 0 0;
    position: relative;
    z-index: 1;
    overflow: hidden;
  }
  .liquid {
    position: absolute;
    bottom: 0;
    width: 100%;
    transition: height 0.3s ease, background 0.3s ease;
  }
  .bulb {
    width: 14px;
    height: 14px;
    border-radius: 50%;
    margin-top: -4px;
    z-index: 2;
    transition: background 0.3s ease;
  }
  .info {
    display: flex;
    flex-direction: column;
  }
  .value {
    font-size: 16px;
    font-weight: 700;
    color: var(--text-main);
  }
  .label {
    font-size: 10px;
    color: var(--text-muted);
  }
</style>
