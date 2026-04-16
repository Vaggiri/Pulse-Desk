<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  
  export let data: number[] = [];
  export let max: number = 100;
  export let color: string = '#00f5ff';
  
  let canvas: HTMLCanvasElement;
  let rafId: number;

  function draw() {
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const width = canvas.width;
    const height = canvas.height;
    
    ctx.clearRect(0, 0, width, height);

    // Draw Grid
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.05)';
    ctx.lineWidth = 1;
    ctx.beginPath();
    for(let i=0; i<4; i++) {
        const y = height - (height * i / 4);
        ctx.moveTo(0, y);
        ctx.lineTo(width, y);
    }
    ctx.stroke();

    if (data.length < 2) return;

    // Draw Line
    ctx.beginPath();
    const step = width / (120 - 1); // 120 max points
    
    for (let i = 0; i < data.length; i++) {
      const x = i * step;
      const pct = Math.min(1, data[i] / max);
      const y = height - (pct * height);
      if (i === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }

    ctx.strokeStyle = color;
    ctx.lineWidth = 2;
    ctx.stroke();

    // Fill area
    ctx.lineTo((data.length - 1) * step, height);
    ctx.lineTo(0, height);
    ctx.closePath();
    
    const gradient = ctx.createLinearGradient(0, 0, 0, height);
    gradient.addColorStop(0, `${color}40`); // 25% opacity
    gradient.addColorStop(1, `${color}00`); // transparent
    ctx.fillStyle = gradient;
    ctx.fill();

    rafId = requestAnimationFrame(draw);
  }

  $: {
      if (data && canvas) {
          // Trigger redraw when data updates
          cancelAnimationFrame(rafId);
          rafId = requestAnimationFrame(draw);
      }
  }

  onMount(() => {
    rafId = requestAnimationFrame(draw);
  });

  onDestroy(() => {
    cancelAnimationFrame(rafId);
  });
</script>

<div class="wave-graph">
  <!-- Use internal resolution higher than display for crisp rendering -->
  <canvas bind:this={canvas} width="600" height="150"></canvas>
</div>

<style>
  .wave-graph {
    width: 100%;
    height: 100px;
  }
  canvas {
    width: 100%;
    height: 100%;
  }
</style>
