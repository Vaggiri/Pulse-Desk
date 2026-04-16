<script lang="ts">
   import * as d3 from 'd3';
   import { onMount } from 'svelte';
   
   export let data: number[] = [];
   export let max: number = 100;
   export let color: string = '#00f5ff';
   
   let svgPath: SVGPathElement;
   let svgArea: SVGPathElement;
   
   $: {
     if (data.length > 0 && svgPath && svgArea) {
       const width = 300;
       const height = 100;
       
       const x = d3.scaleLinear()
           .domain([0, 119]) // Max 120 historic points
           .range([0, width]);
       const y = d3.scaleLinear()
           .domain([0, max])
           .range([height, 0]);
           
       const line = d3.line<number>()
         .x((d, i) => x(i))
         .y(d => y(d))
         .curve(d3.curveMonotoneX);
         
       const area = d3.area<number>()
         .x((d, i) => x(i))
         .y0(height)
         .y1(d => y(d))
         .curve(d3.curveMonotoneX);
         
       const lineString = line(data) || "";
       const areaString = area(data) || "";
       
       d3.select(svgPath)
         .interrupt()
         .transition()
         .duration(300)
         .attr('d', lineString);
         
       d3.select(svgArea)
         .interrupt()
         .transition()
         .duration(300)
         .attr('d', areaString);
     }
   }
</script>

<div class="area-graph">
  <svg viewBox="0 0 300 100" preserveAspectRatio="none">
    <defs>
      <linearGradient id="areaGradient" x1="0" y1="0" x2="0" y2="1">
        <stop offset="0%" stop-color={color} stop-opacity="0.4" />
        <stop offset="100%" stop-color={color} stop-opacity="0" />
      </linearGradient>
    </defs>
    <path bind:this={svgArea} fill="url(#areaGradient)" />
    <path bind:this={svgPath} fill="none" stroke={color} stroke-width="2" />
  </svg>
</div>

<style>
  .area-graph {
    width: 100%;
    height: 100%;
  }
  svg {
    width: 100%;
    height: 100%;
    overflow: visible;
  }
</style>
