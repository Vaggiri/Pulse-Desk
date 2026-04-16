<script lang="ts">
  import { sensorSnapshot } from "../../lib/store";
  import { historyStore } from "../../lib/history";
  import MetricCard from "../cards/MetricCard.svelte";
  import DeviceCard from "../cards/DeviceCard.svelte";
  import Heatmap from "../graphs/Heatmap.svelte";
  import AreaGraph from "../graphs/AreaGraph.svelte";
  import TempGauge from "../gauges/TempGauge.svelte";

  $: s = $sensorSnapshot;
  $: h = $historyStore;
  
  $: power_w = s?.cpu?.package_power_w || 0;
  $: cpuHist = h.map(x => x.cpu.usage_total);
</script>

<div class="cpu-panel animate-fade-in">
  <DeviceCard 
    name={s?.cpu?.model_name || "Unknown CPU"} 
    detail="{s?.cpu?.core_count || 0} Cores / {s?.cpu?.core_count ? s.cpu.core_count * 2 : 0} Threads" 
    icon="▦" 
  />

  <div class="top-metrics">
    <MetricCard title="CPU USAGE" value={(s?.cpu?.usage_total || 0).toFixed(1)} unit="%">
      <AreaGraph data={cpuHist} max={100} color="var(--accent-glow)" />
    </MetricCard>
    <MetricCard title="CLOCK" value={(s?.cpu?.freq_per_core?.[0] || 0) / 1000} unit="GHz" />
    <MetricCard title="POWER" value={power_w.toFixed(1)} unit="W" />
    <MetricCard title="VCORE" value={(s?.cpu?.vcore_v || 0).toFixed(3)} unit="V" />
  </div>

  <div class="core-grid">
    <div class="box">
      <div class="label">PER-CORE HEATMAP</div>
      <Heatmap data={s?.cpu?.usage_per_core || []} />
    </div>
    <div class="box thermals">
       <div class="label">PACKAGE TEMP</div>
       <TempGauge value={s?.cpu?.package_temp_c || 0} label="PACKAGE" />
    </div>
  </div>
</div>

<style>
  .animate-fade-in { animation: fadeIn 0.3s ease; }
  @keyframes fadeIn { from { opacity: 0; transform: translateX(10px); } to { opacity: 1; transform: none; } }

  .cpu-panel {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  .top-metrics {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 20px;
  }
  .core-grid {
    display: grid;
    grid-template-columns: 2fr 1fr;
    gap: 20px;
  }
  .box {
    background: rgba(0,0,0,0.3);
    border: 1px solid var(--border-color);
    padding: 20px;
    border-radius: 12px;
  }
  .thermals {
    display: flex;
    flex-direction: column;
    align-items: center;
  }
  .label {
    font-family: 'Orbitron', sans-serif;
    color: var(--text-muted);
    margin-bottom: 15px;
    font-size: 14px;
  }
</style>
