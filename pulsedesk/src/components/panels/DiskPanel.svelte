<script lang="ts">
  import { sensorSnapshot } from "../../lib/store";
  import DeviceCard from "../cards/DeviceCard.svelte";
  import MetricCard from "../cards/MetricCard.svelte";
  import SparkLine from "../graphs/SparkLine.svelte";

  $: s = $sensorSnapshot;
  $: disks = s?.disks || [];
</script>

<div class="disk-panel animate-fade-in">
  {#if disks.length === 0}
    <div class="empty">No Disks Found</div>
  {:else}
    {#each disks as disk}
      <div class="disk-grid">
        <DeviceCard name={disk.name} detail={disk.model} icon="◧" />
        
        <div class="metrics">
          <MetricCard title="READ" value={disk.read_mbps.toFixed(1)} unit="MB/s" accent="#39ff14">
             <SparkLine data={[0, disk.read_mbps, disk.read_mbps * 0.8, disk.read_mbps]} color="#39ff14" />
          </MetricCard>
          <MetricCard title="WRITE" value={disk.write_mbps.toFixed(1)} unit="MB/s" accent="#ff8c00">
             <SparkLine data={[0, disk.write_mbps, disk.write_mbps * 1.2, disk.write_mbps]} color="#ff8c00" />
          </MetricCard>
          <MetricCard title="TEMP" value={disk.temp_c.toFixed(1)} unit="°C" />
          <MetricCard title="HEALTH" value={disk.health_pct.toFixed(0)} unit="%" />
        </div>
      </div>
    {/each}
  {/if}
</div>

<style>
  .animate-fade-in { animation: fadeIn 0.3s ease; }
  @keyframes fadeIn { from { opacity: 0; transform: translateX(10px); } to { opacity: 1; transform: none; } }

  .disk-panel {
    display: flex;
    flex-direction: column;
    gap: 30px;
  }
  .disk-grid {
    display: flex;
    flex-direction: column;
    gap: 15px;
    background: rgba(0,0,0,0.2);
    padding: 15px;
    border-radius: 12px;
    border: 1px solid var(--border-color);
  }
  .metrics {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
    gap: 15px;
  }
  .empty {
    color: var(--text-muted);
    text-align: center;
    padding: 40px;
    font-family: 'Orbitron', sans-serif;
  }
</style>
