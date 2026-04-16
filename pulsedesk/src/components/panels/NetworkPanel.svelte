<script lang="ts">
  import { sensorSnapshot } from "../../lib/store";
  import MetricCard from "../cards/MetricCard.svelte";
  import SparkLine from "../graphs/SparkLine.svelte";

  $: s = $sensorSnapshot;
  $: networks = s?.network || [];
</script>

<div class="network-panel animate-fade-in">
  <div class="title orbitron">NETWORK ADAPTERS</div>
  
  {#if networks.length === 0}
    <div class="empty">No Network Interfaces</div>
  {:else}
    <div class="grid">
      {#each networks as net}
        <div class="adapter-card">
          <div class="header">
            <span class="icon">⇄</span>
            <span class="name">{net.name}</span>
          </div>
          <div class="metrics">
            <MetricCard title="DOWNLOAD" value={net.download_mbps.toFixed(2)} unit="MB/s" accent="#00ffaa">
               <SparkLine data={[0, net.download_mbps, Math.max(0, net.download_mbps - 1), net.download_mbps]} color="#00ffaa" />
            </MetricCard>
            <MetricCard title="UPLOAD" value={net.upload_mbps.toFixed(2)} unit="MB/s" accent="#ff8c00">
               <SparkLine data={[0, net.upload_mbps, net.upload_mbps*0.5, net.upload_mbps]} color="#ff8c00" />
            </MetricCard>
            <MetricCard title="SENT DATA" value={net.total_sent_gb.toFixed(2)} unit="GB" />
            <MetricCard title="RECV DATA" value={net.total_recv_gb.toFixed(2)} unit="GB" />
          </div>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .animate-fade-in { animation: fadeIn 0.3s ease; }
  @keyframes fadeIn { from { opacity: 0; transform: translateX(10px); } to { opacity: 1; transform: none; } }

  .title {
    color: var(--text-muted);
    font-size: 16px;
    margin-bottom: 20px;
  }
  .grid {
    display: flex;
    flex-direction: column;
    gap: 30px;
  }
  .adapter-card {
    background: rgba(0,0,0,0.3);
    border: 1px solid var(--border-color);
    padding: 20px;
    border-radius: 12px;
  }
  .header {
    display: flex;
    align-items: center;
    margin-bottom: 20px;
    font-size: 18px;
    font-weight: bold;
  }
  .icon {
    font-size: 24px;
    margin-right: 15px;
    color: var(--accent-glow);
  }
  .name {
    font-family: 'JetBrains Mono', monospace;
  }
  .metrics {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 20px;
  }
  .empty {
    color: var(--text-muted);
    text-align: center;
    padding: 40px;
    font-family: 'Orbitron', sans-serif;
  }
</style>
