<script lang="ts">
  import { onMount } from 'svelte';
  export let value: number = 0;
  export let max: number = 100;
  export let label: string = "";
  export let unit: string = "%";
  
  $: percentage = Math.min(100, Math.max(0, (value / max) * 100));
  
  // Color calculation based on value
  $: color = percentage < 60 ? 'var(--accent-glow)' 
           : percentage < 80 ? 'var(--warn-amber)' 
           : 'var(--alert-red)';

  const radius = 50;
  const circumference = 2 * Math.PI * radius;
  $: offset = circumference - (percentage / 100) * circumference;
</script>

<div class="gauge-container">
  <svg viewBox="0 0 120 120">
    <filter id="glow">
      <feGaussianBlur stdDeviation="3" result="coloredBlur"/>
      <feMerge>
        <feMergeNode in="coloredBlur"/>
        <feMergeNode in="SourceGraphic"/>
      </feMerge>
    </filter>
    
    <!-- Background track -->
    <circle 
      class="bg" 
      cx="60" cy="60" r="50" 
      stroke-width="8"
    />
    
    <!-- Animated value ring -->
    <circle 
      class="value" 
      cx="60" cy="60" r="50" 
      stroke-width="8" 
      stroke={color}
      stroke-dasharray={circumference}
      stroke-dashoffset={offset}
      filter="url(#glow)"
    />
  </svg>
  
  <div class="content">
    <div class="value-text orbitron" style="color: {color}">{Math.round(value)}</div>
    <div class="unit">{unit}</div>
    <div class="label">{label}</div>
  </div>
</div>

<style>
  .gauge-container {
    position: relative;
    width: 140px;
    height: 140px;
    display: flex;
    justify-content: center;
    align-items: center;
  }
  svg {
    width: 120px;
    height: 120px;
    transform: rotate(-90deg);
  }
  circle {
    fill: none;
  }
  .bg {
    stroke: rgba(255, 255, 255, 0.05);
  }
  .value {
    stroke-linecap: round;
    transition: stroke-dashoffset 0.3s ease, stroke 0.3s ease;
  }
  .content {
    position: absolute;
    text-align: center;
  }
  .value-text {
    font-size: 24px;
    font-weight: 700;
  }
  .unit {
    font-size: 10px;
    color: var(--text-muted);
  }
  .label {
    position: absolute;
    bottom: -25px;
    width: 100%;
    font-size: 11px;
    color: var(--text-main);
    text-align: center;
    text-transform: uppercase;
  }
</style>
