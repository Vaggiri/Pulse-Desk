<script lang="ts">
  export let data: number[] = []; // Array of loads [0-100]
  
  function getColor(val: number) {
      if (val < 30) return '#00f5ff';
      if (val < 60) return '#00ffaa';
      if (val < 85) return '#f59e0b';
      return '#ef4444';
  }
</script>

<div class="heatmap">
  {#each data as coreLoad, i}
    <div class="core-cell" 
         style="background: {getColor(coreLoad)}; opacity: {0.3 + (coreLoad/100) * 0.7}">
         <span class="label">C{i}</span>
         <span class="val">{Math.round(coreLoad)}%</span>
    </div>
  {/each}
</div>

<style>
  .heatmap {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(40px, 1fr));
    gap: 4px;
    width: 100%;
  }
  .core-cell {
    aspect-ratio: 1;
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center;
    border-radius: 4px;
    font-size: 10px;
    color: #fff;
    text-shadow: 0 0 2px #000;
    transition: all 0.3s;
  }
  .label {
    opacity: 0.7;
    font-size: 8px;
  }
  .val {
    font-weight: bold;
    font-family: 'JetBrains Mono', monospace;
  }
</style>
