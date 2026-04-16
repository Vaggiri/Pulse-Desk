<script lang="ts">
  export let name: string = "Device Name";
  export let detail: string = "Driver / Firmware";
  export let icon: string = "💻";
</script>

<div class="device-card">
  <div class="icon">{icon}</div>
  <div class="info">
    <div class="name">{name}</div>
    <div class="detail">{detail}</div>
  </div>
</div>

<style>
  .device-card {
    display: flex;
    align-items: center;
    background: rgba(255,255,255,0.05);
    padding: 15px;
    border-radius: 8px;
    border: 1px solid var(--border-color);
  }
  .icon {
    font-size: 24px;
    background: rgba(255,255,255,0.1);
    width: 40px;
    height: 40px;
    display: flex;
    justify-content: center;
    align-items: center;
    border-radius: 50%;
    margin-right: 15px;
  }
  .name {
    font-weight: bold;
    font-size: 14px;
  }
  .detail {
    font-size: 11px;
    color: var(--text-muted);
  }
</style>
