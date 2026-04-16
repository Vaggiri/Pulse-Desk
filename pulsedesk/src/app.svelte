<script lang="ts">
  import { onMount } from "svelte";
  import Sidebar from "./components/layout/Sidebar.svelte";
  import Titlebar from "./components/layout/Titlebar.svelte";
  import StatusBar from "./components/layout/StatusBar.svelte";
  import Overview from "./components/panels/Overview.svelte";
  import CpuPanel from "./components/panels/CpuPanel.svelte";
  import GpuPanel from "./components/panels/GpuPanel.svelte";
  import MemoryPanel from "./components/panels/MemoryPanel.svelte";
  import DiskPanel from "./components/panels/DiskPanel.svelte";
  import NetworkPanel from "./components/panels/NetworkPanel.svelte";
  import SensorsPanel from "./components/panels/SensorsPanel.svelte";
  import { listenToTelemetry } from "./lib/tauri";
  import { initTheme } from "./lib/theme";

  let activeTab = "overview";

  onMount(async () => {
    initTheme();
    await listenToTelemetry();
  });
</script>

<div class="app-container">
  <Titlebar />
  
  <div class="main-content">
    <Sidebar bind:activeTab />
    
    <div class="panel-container">
      {#if activeTab === "overview"}
        <Overview />
      {:else if activeTab === "cpu"}
        <CpuPanel />
      {:else if activeTab === "gpu"}
        <GpuPanel />
      {:else if activeTab === "memory"}
        <MemoryPanel />
      {:else if activeTab === "disk"}
        <DiskPanel />
      {:else if activeTab === "network"}
        <NetworkPanel />
      {:else if activeTab === "sensors"}
        <SensorsPanel />
      {/if}
    </div>
  </div>

  <StatusBar />
</div>

<style>
  .app-container {
    display: flex;
    flex-direction: column;
    height: 100%;
    width: 100%;
  }

  .main-content {
    display: flex;
    flex: 1;
    overflow: hidden;
  }

  .panel-container {
    flex: 1;
    overflow-y: auto;
    padding: 20px;
    background: radial-gradient(circle at center, rgba(0,245,255,0.05) 0%, transparent 70%);
  }
</style>
