<script lang="ts">
  export let message: string = "";
  export let time: string = "";
</script>

<div class="alert-card">
  <div class="icon">⚠</div>
  <div class="content">
    <div class="msg">{message}</div>
    <div class="time">{time}</div>
  </div>
</div>

<style>
  .alert-card {
    background: rgba(239, 68, 68, 0.1);
    border-left: 4px solid var(--alert-red);
    padding: 10px 15px;
    border-radius: 4px;
    display: flex;
    align-items: center;
    margin-bottom: 10px;
    animation: flash 1s;
  }
  @keyframes flash {
    0% { background: rgba(239, 68, 68, 0.4); }
    100% { background: rgba(239, 68, 68, 0.1); }
  }
  .icon {
    color: var(--alert-red);
    font-size: 20px;
    margin-right: 15px;
  }
  .msg {
    font-size: 13px;
    color: var(--text-main);
  }
  .time {
    font-size: 11px;
    color: var(--text-muted);
  }
</style>
