<script lang="ts">
  import { sensorSnapshot, alertsCount } from "../../lib/store";

  $: uptime = $sensorSnapshot?.meta?.uptime_seconds || 0;
  $: hours = Math.floor(uptime / 3600);
  $: mins = Math.floor((uptime % 3600) / 60);
  $: secs = uptime % 60;
  
  $: power = ($sensorSnapshot?.power?.system_estimated_w || 0).toFixed(1);
</script>

<div class="statusbar">
  <div class="left">
    <span>UPTIME: {hours}h {mins}m {secs}s</span>
  </div>
  <div class="right">
    {#if $alertsCount > 0}
      <span class="alerts">ALERTS: {$alertsCount}</span>
    {/if}
    <span>TOTAL PWR: {power} W</span>
  </div>
</div>

<style>
  .statusbar {
    height: 30px;
    background: var(--panel-bg);
    border-top: 1px solid var(--border-color);
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0 20px;
    font-size: 11px;
    color: var(--text-muted);
  }
  .alerts {
    color: var(--alert-red);
    margin-right: 15px;
    font-weight: bold;
    animation: pulse-alert 2s infinite;
  }
  @keyframes pulse-alert {
    0% { opacity: 1; }
    50% { opacity: 0.5; }
    100% { opacity: 1; }
  }
</style>
