<script lang="ts">
  import { sensorSnapshot } from "../../lib/store";
  import MetricCard from "../cards/MetricCard.svelte";
  import LinearGauge from "../gauges/LinearGauge.svelte";

  $: s = $sensorSnapshot;
  
  $: used = s?.memory?.used_gb || 0;
  $: total = s?.memory?.total_gb || 1; // avoid / 0
</script>

<div class="memory-panel animate-fade-in">
  <div class="top-metrics">
    <MetricCard title="RAM USED" value={used.toFixed(1)} unit="GB" accent="#00f5ff" />
    <MetricCard title="RAM TOTAL" value={total.toFixed(1)} unit="GB" />
    <MetricCard title="RAM SPEED" value={s?.memory?.speed_mhz || 0} unit="MHz" />
    <MetricCard title="DRAM VOLTAGE" value={(s?.memory?.dram_voltage_v || 0).toFixed(3)} unit="V" />
  </div>

  <div class="box">
    <div class="label">MEMORY ALLOCATION</div>
    <div class="fill-bar">
      <LinearGauge value={used} max={total} label="System RAM usage" />
    </div>
  </div>
</div>

<style>
  .animate-fade-in { animation: fadeIn 0.3s ease; }
  @keyframes fadeIn { from { opacity: 0; transform: translateX(10px); } to { opacity: 1; transform: none; } }

  .memory-panel {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  .top-metrics {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 20px;
  }
  .box {
    background: rgba(0,0,0,0.3);
    border: 1px solid var(--border-color);
    padding: 20px;
    border-radius: 12px;
  }
  .label {
    font-family: 'Orbitron', sans-serif;
    color: var(--text-muted);
    margin-bottom: 20px;
    font-size: 14px;
  }
  .fill-bar {
    padding: 10px 0;
  }
</style>
