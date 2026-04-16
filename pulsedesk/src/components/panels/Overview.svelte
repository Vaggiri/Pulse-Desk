<script lang="ts">
  import { sensorSnapshot, historyStore } from "../../lib/store";
  import { historyStore as globalHistory } from "../../lib/history";
  import RadialGauge from "../gauges/RadialGauge.svelte";
  import WaveGraph from "../graphs/WaveGraph.svelte";
  import Heatmap from "../graphs/Heatmap.svelte";
  import TempGauge from "../gauges/TempGauge.svelte";

  $: s = $sensorSnapshot;
  $: h = $globalHistory;
  
  $: cpuHist = h.map(x => x.cpu.usage_total);
  $: gpuHist = h.map(x => x.gpu.utilization_pct);
  $: memHist = h.map(x => (x.memory.used_gb / x.memory.total_gb) * 100);
</script>

<div class="overview animate-fade-in">
  <!-- Top Row: Gauges -->
  <div class="gauges-row">
    <RadialGauge value={s?.cpu?.usage_total || 0} label="CPU USAGE" />
    <RadialGauge value={s?.gpu?.utilization_pct || 0} label="GPU USAGE" />
    <RadialGauge value={(s?.memory?.used_gb / (s?.memory?.total_gb || 1)) * 100 || 0} label="RAM USAGE" />
    <RadialGauge value={s?.disks?.[0]?.read_mbps || 0} max={5000} label="DISK I/O" unit="MB/s" />
  </div>

  <div class="middle-grids">
    <!-- Center Left: Graphs & Heatmap -->
    <div class="graphs-section">
      <div class="graph-box">
         <div class="label orbitron">CPU HISTORY</div>
         <WaveGraph data={cpuHist} max={100} color="var(--accent-glow)" />
      </div>
      <div class="graph-box">
         <div class="label orbitron">GPU HISTORY</div>
         <WaveGraph data={gpuHist} max={100} color="#39ff14" />
      </div>
      <div class="graph-box">
         <div class="label orbitron">CPU CORES</div>
         <Heatmap data={s?.cpu?.usage_per_core || []} />
      </div>
    </div>
    
    <!-- Center Right: Temps & Voltages -->
    <div class="sensors-section">
      <div class="temps-list">
         <div class="label orbitron">THERMALS</div>
         <div class="temp-grid">
           <TempGauge value={s?.temps?.cpu_package || 0} label="CPU" />
           <TempGauge value={s?.temps?.gpu_core || 0} label="GPU" />
           <TempGauge value={s?.temps?.vrm || 0} label="VRM" />
         </div>
      </div>
      <div class="stats-table">
         <div class="label orbitron">SYSTEM SUMMARY</div>
         <table>
           <tr><td>GPU VRAM</td><td class="val">{s?.gpu?.vram_used_mb || 0} MB</td></tr>
           <tr><td>GPU CLOCK</td><td class="val">{s?.gpu?.core_clock_mhz || 0} MHz</td></tr>
           <tr><td>RAM SPEED</td><td class="val">{s?.memory?.speed_mhz || 0} MHz</td></tr>
           <tr><td>PKG POWER</td><td class="val">{s?.power?.cpu_package_w || 0} W</td></tr>
         </table>
      </div>
    </div>
  </div>
</div>

<style>
  .animate-fade-in { animation: fadeIn 0.3s ease; }
  @keyframes fadeIn { from { opacity: 0; transform: translateY(10px); } to { opacity: 1; transform: none; } }
  
  .overview {
    display: flex;
    flex-direction: column;
    gap: 30px;
  }
  .gauges-row {
    display: flex;
    justify-content: space-around;
    padding: 20px;
    background: rgba(0,0,0,0.3);
    border-radius: 12px;
    border: 1px solid var(--border-color);
  }
  .middle-grids {
    display: flex;
    gap: 30px;
  }
  .graphs-section, .sensors-section {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  .graph-box, .temps-list, .stats-table {
    background: rgba(0,0,0,0.3);
    border: 1px solid var(--border-color);
    padding: 15px;
    border-radius: 12px;
  }
  .label {
    font-size: 14px;
    color: var(--text-muted);
    margin-bottom: 10px;
  }
  .temp-grid {
    display: flex;
    gap: 15px;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
  }
  td {
    padding: 8px 0;
    border-bottom: 1px solid rgba(255,255,255,0.05);
  }
  .val {
    text-align: right;
    font-family: 'JetBrains Mono', monospace;
    color: var(--accent-glow);
  }
</style>
