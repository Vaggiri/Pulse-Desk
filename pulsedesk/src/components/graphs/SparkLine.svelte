<script lang="ts">
  export let data: number[] = [];
  export let color: string = "#00f5ff";
  
  $: max = Math.max(...data, 1);
  // Normalize the points
  $: points = data.map((d, i) => {
      const x = (i / (Math.max(data.length - 1, 1))) * 100;
      const y = 100 - (d / max) * 100;
      return `${x},${y}`;
  }).join(' ');
</script>

<svg class="sparkline" viewBox="0 -5 100 110" preserveAspectRatio="none">
    <polyline fill="none" stroke={color} stroke-width="4" {points} stroke-linejoin="round" />
</svg>

<style>
  .sparkline {
    width: 60px;
    height: 20px;
    overflow: visible;
  }
</style>
