<script lang="ts">
  import { sensorSnapshot } from "../../lib/store";
  import { historyStore } from "../../lib/history";
  import MetricCard from "../cards/MetricCard.svelte";
  import DeviceCard from "../cards/DeviceCard.svelte";
  import AreaGraph from "../graphs/AreaGraph.svelte";
  import RadialGauge from "../gauges/RadialGauge.svelte";

  $: s = $sensorSnapshot;
  $: h = $historyStore;
  
  $: memHist = h.map(x => x.gpu.mem_utilization_pct);
</script>

<div class="gpu-panel animate-fade-in">
  <DeviceCard 
    name={s?.gpu?.name || "Unknown GPU"} 
    detail="Driver: {s?.gpu?.driver_version || 'N/A'}" 
    icon="▤" 
  />

  <div class="gauges">
    <RadialGauge value={s?.gpu?.utilization_pct || 0} label="CORE LIMIT" />
    <RadialGauge value={s?.gpu?.vram_used_mb || 0} max={Math.max(s?.gpu?.vram_total_mb || 1, 1)} label="VRAM" unit="MB" />
    <RadialGauge value={s?.gpu?.temp_c || 0} max={110} label="TEMP" unit="°C" />
    <RadialGauge value={s?.gpu?.fan_pct || 0} label="FAN LIMIT" />
  </div>

  <div class="top-metrics">
    <MetricCard title="VRAM USAGE" value={s?.gpu?.vram_used_mb || 0} unit="MB">
      <AreaGraph data={memHist} max={100} color="#39ff14" />
    </MetricCard>
    <MetricCard title="CORE CLOCK" value={s?.gpu?.core_clock_mhz || 0} unit="MHz" />
    <MetricCard title="MEM CLOCK" value={s?.gpu?.mem_clock_mhz || 0} unit="MHz" />
    <MetricCard title="POWER" value={(s?.gpu?.power_w || 0).toFixed(1)} unit="W" />
  </div>
</div>

<style>
  .animate-fade-in { animation: fadeIn 0.3s ease; }
  @keyframes fadeIn { from { opacity: 0; transform: translateX(10px); } to { opacity: 1; transform: none; } }

  .gpu-panel {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  .gauges {
    display: flex;
    justify-content: space-around;
    padding: 20px;
    background: rgba(0,0,0,0.3);
    border: 1px solid var(--border-color);
    border-radius: 12px;
  }
  .top-metrics {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 20px;
  }
</style>
