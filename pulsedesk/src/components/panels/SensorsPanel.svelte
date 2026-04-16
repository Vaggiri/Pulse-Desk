<script lang="ts">
  import { sensorSnapshot } from "../../lib/store";

  $: s = $sensorSnapshot;
  $: voltages = s?.voltages || { vcore: 0, soc: 0, dram: 0, v12: 0, v5: 0, v3_3: 0, vbat: 0 };
</script>

<div class="sensors-panel animate-fade-in">
  <div class="box">
    <div class="label orbitron">VOLTAGE RAILS</div>
    <table>
      <tr><td>CPU VCore</td><td class="val">{voltages.vcore.toFixed(3)} V</td></tr>
      <tr><td>SOC Voltage</td><td class="val">{voltages.soc.toFixed(3)} V</td></tr>
      <tr><td>DRAM Voltage</td><td class="val">{voltages.dram.toFixed(3)} V</td></tr>
      <tr><td>+12V Rail</td><td class="val">{voltages.v12.toFixed(3)} V</td></tr>
      <tr><td>+5V Rail</td><td class="val">{voltages.v5.toFixed(3)} V</td></tr>
      <tr><td>+3.3V Rail</td><td class="val">{voltages.v3_3.toFixed(3)} V</td></tr>
      <tr><td>VBAT</td><td class="val">{voltages.vbat.toFixed(3)} V</td></tr>
    </table>
  </div>
</div>

<style>
  .animate-fade-in { animation: fadeIn 0.3s ease; }
  @keyframes fadeIn { from { opacity: 0; transform: translateX(10px); } to { opacity: 1; transform: none; } }

  .box {
    background: rgba(0,0,0,0.3);
    border: 1px solid var(--border-color);
    padding: 20px;
    border-radius: 12px;
    max-width: 400px;
  }
  .label {
    color: var(--text-muted);
    margin-bottom: 20px;
    font-size: 16px;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 14px;
    font-family: 'JetBrains Mono', monospace;
  }
  td {
    padding: 10px 0;
    border-bottom: 1px solid rgba(255,255,255,0.05);
  }
  .val {
    text-align: right;
    color: var(--accent-glow);
    font-weight: bold;
  }
</style>
