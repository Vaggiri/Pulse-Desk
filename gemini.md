You are an expert Rust + Tauri 2.0 + Svelte developer. Build a complete, 
production-ready desktop application called "PulseDesk" — a stunning real-time 
PC health monitoring dashboard that makes Windows Task Manager look primitive.

═══════════════════════════════════════════════════════════
PROJECT STRUCTURE
═══════════════════════════════════════════════════════════

Generate the COMPLETE file tree and ALL file contents:

pulsedesk/
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── build.rs
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   ├── hardware/
│   │   │   ├── mod.rs
│   │   │   ├── cpu.rs         # CPU usage, freq, voltage, power (RAPL/MSR)
│   │   │   ├── gpu.rs         # NVML + AMD ADL — watts, voltage, VRAM, clocks
│   │   │   ├── memory.rs      # RAM usage, speed, voltage (XMP profile)
│   │   │   ├── disk.rs        # I/O bytes/s, temp, S.M.A.R.T health
│   │   │   ├── network.rs     # Per-adapter upload/download bytes/s
│   │   │   ├── temps.rs       # All temperature sensors (CPU, GPU, MB, NVMe)
│   │   │   ├── power.rs       # Package power, GPU TDP%, battery watt-hours
│   │   │   └── sensors.rs     # Voltage rails: VCore, DRAM, SOC, 12V, 5V, 3.3V
│   │   ├── commands/
│   │   │   ├── mod.rs
│   │   │   ├── snapshot.rs    # #[tauri::command] get_full_snapshot()
│   │   │   └── history.rs     # #[tauri::command] get_history(metric, seconds)
│   │   └── monitor/
│   │       ├── mod.rs
│   │       └── ticker.rs      # Background thread emitting events every 500ms
│   └── sidecar/
│       └── lhm_bridge/        # .NET sidecar for LibreHardwareMonitor
│           ├── Program.cs     # Reads all LHM sensors, prints JSON to stdout
│           └── lhm_bridge.csproj
├── src/
│   ├── app.svelte
│   ├── main.ts
│   ├── lib/
│   │   ├── tauri.ts           # invoke() + listen() wrappers with TypeScript types
│   │   ├── store.ts           # Svelte writable stores for all live metrics
│   │   ├── history.ts         # Ring-buffer history store (last 60s per metric)
│   │   └── theme.ts           # CSS variable theme engine (5 cockpit themes)
│   ├── components/
│   │   ├── layout/
│   │   │   ├── Sidebar.svelte       # Icon nav: Overview, CPU, GPU, Memory, Disk, Network, Sensors
│   │   │   ├── Titlebar.svelte      # Custom draggable titlebar with minimize/maximize/close
│   │   │   └── StatusBar.svelte     # Bottom bar: uptime, total power draw, alert count
│   │   ├── gauges/
│   │   │   ├── RadialGauge.svelte   # Animated SVG radial gauge (0–100%)
│   │   │   ├── LinearGauge.svelte   # Horizontal bar with glow effect
│   │   │   ├── TempGauge.svelte     # Thermometer with color zones (green/amber/red)
│   │   │   └── PowerGauge.svelte    # Watt meter with TDP% ring
│   │   ├── graphs/
│   │   │   ├── WaveGraph.svelte     # Canvas scrolling waveform (60s history)
│   │   │   ├── AreaGraph.svelte     # D3 animated area chart with gradient fill
│   │   │   ├── Heatmap.svelte       # Per-core CPU load heatmap grid
│   │   │   └── SparkLine.svelte     # Tiny inline sparkline for table rows
│   │   ├── cards/
│   │   │   ├── MetricCard.svelte    # Reusable card: icon + value + trend + graph
│   │   │   ├── AlertCard.svelte     # Threshold breach notification card
│   │   │   └── DeviceCard.svelte    # Hardware device info (name, model, driver)
│   │   └── panels/
│   │       ├── Overview.svelte      # Full cockpit dashboard — all metrics at a glance
│   │       ├── CpuPanel.svelte      # Per-core usage heatmap + voltage + power + clocks
│   │       ├── GpuPanel.svelte      # GPU util, VRAM, temp, voltage, power draw, clocks
│   │       ├── MemoryPanel.svelte   # RAM used/free, speed, voltage, slot info
│   │       ├── DiskPanel.svelte     # Per-disk I/O graph, temp, health score, S.M.A.R.T table
│   │       ├── NetworkPanel.svelte  # Per-adapter upload/download graph + total bandwidth
│   │       └── SensorsPanel.svelte  # ALL voltage rails, ALL temps, ALL fan RPMs in one view
├── index.html
├── vite.config.ts
├── svelte.config.js
├── tsconfig.json
└── package.json

═══════════════════════════════════════════════════════════
HARDWARE METRICS — CAPTURE ALL OF THESE
═══════════════════════════════════════════════════════════

CPU:
  - Total usage % + per-core usage %
  - Base clock, current clock (MHz per core)
  - CPU package power (watts) via Intel RAPL or AMD SMU
  - VCore voltage (volts)
  - Package temp + per-core temp
  - TDP usage % (current watts / TDP watts)
  - CPU model name, core/thread count

GPU (NVIDIA via NVML, AMD via ADL):
  - Core utilization %, memory utilization %
  - Core clock MHz, memory clock MHz
  - VRAM used / total (MB)
  - GPU core temperature
  - GPU power draw (watts), TDP limit (watts), TDP%
  - GPU core voltage (mV)
  - Fan speed (RPM + %)
  - PCIe bandwidth (MB/s read/write)
  - GPU name, VRAM type, driver version

Memory:
  - Used / Available / Total (GB)
  - Memory speed (MHz), type (DDR4/DDR5)
  - XMP/EXPO profile active
  - DRAM voltage (V) — from LHM
  - Slot usage (populated slots)

Disk:
  - Read MB/s + Write MB/s per disk
  - Disk temperature (°C)
  - S.M.A.R.T health status
  - Disk model, type (SSD/HDD/NVMe), capacity

Network:
  - Upload MB/s + Download MB/s per adapter
  - Total bytes sent / received (session)
  - Adapter name, IP address, link speed

Voltage Sensors (via LibreHardwareMonitor sidecar):
  - CPU VCore (V)
  - CPU SOC voltage (V)
  - DRAM voltage (V)
  - +12V rail (V)
  - +5V rail (V)
  - +3.3V rail (V)
  - VBAT (V) (CMOS battery)
  - GPU core voltage (mV)
  - Any additional motherboard EC voltages

Temperature Sensors:
  - CPU package + per-core
  - GPU core
  - Motherboard / System temp
  - NVMe drive temps
  - VRM temperature (if available)

Fan Sensors:
  - CPU fan RPM
  - GPU fan RPM
  - Case fan RPMs (all headers)

Power:
  - CPU package power (W)
  - CPU core power (W)
  - GPU power draw (W)
  - System total estimated power (W)

═══════════════════════════════════════════════════════════
UI / VISUAL REQUIREMENTS
═══════════════════════════════════════════════════════════

Aesthetic: Dark cockpit / spacecraft instrument panel
Fonts: "Orbitron" for headings/values, "JetBrains Mono" for numbers
Color themes (user switchable):
  - Neon Cyan (default) — #00f5ff accent, dark navy bg
  - Toxic Green — matrix terminal style
  - Solar Orange — warm amber on charcoal
  - Ghost White — bright clinical on near-black
  - Blood Red — deep crimson military HUD

Animations:
  - All gauges animate smoothly with CSS transitions (300ms ease)
  - WaveGraph scrolls in real time using requestAnimationFrame
  - Numbers count up/down with lerp interpolation (not instant jumps)
  - Alert flashes use @keyframes pulse on the card border
  - Panel transitions: slide-fade with 200ms

Gauge design:
  - RadialGauge: SVG arc, stroke-dasharray animated, glow filter matching theme color
  - Color zones: 0–60% = theme accent, 60–80% = amber #f59e0b, 80–100% = red #ef4444
  - Current value displayed in center with large Orbitron font
  - Unit label below (%, °C, W, V, MHz)

Graphs:
  - WaveGraph: HTML Canvas, 60-second scrolling history, grid lines, value tooltip on hover
  - AreaGraph: D3.js, animated path morph between data updates
  - Heatmap: CSS grid of colored cells (1 per CPU core), color = load intensity

Layout — Overview panel:
  - Top row: 4 large RadialGauges — CPU%, GPU%, RAM%, Disk I/O
  - Middle: scrolling WaveGraphs for CPU and GPU over time
  - Bottom left: per-core heatmap
  - Bottom right: voltage rails table + fan RPM list
  - Far right sidebar: temperature list with TempGauges

Alert system:
  - User configurable thresholds per metric (stored in JSON config file)
  - Visual flash + sound (optional) when threshold breached
  - Alert history log panel

Settings panel:
  - Update interval slider (250ms / 500ms / 1s / 2s)
  - Theme switcher (5 themes)
  - Startup with Windows toggle
  - System tray minimize toggle
  - Alert threshold configuration per sensor
  - Export data to CSV button

═══════════════════════════════════════════════════════════
TAURI CONFIGURATION
═══════════════════════════════════════════════════════════

tauri.conf.json:
  - app name: "PulseDesk"
  - Custom titlebar (decorations: false)
  - Window: 1400x900 minimum, resizable
  - System tray with context menu (Open, Settings, Quit)
  - Single instance enforcement
  - UAC manifest: requireAdministrator (needed for voltage/power readings)
  - Bundle: NSIS installer + portable .exe

Cargo.toml dependencies:
  - tauri = { version = "2", features = ["tray-icon", "shell-sidecar"] }
  - sysinfo = "0.30"
  - nvml-wrapper = "0.10"
  - serde = { version = "1", features = ["derive"] }
  - serde_json = "1"
  - tokio = { version = "1", features = ["full"] }
  - windows = { version = "0.57", features = ["Win32_System_Performance", ...] }

═══════════════════════════════════════════════════════════
DATA FLOW
═══════════════════════════════════════════════════════════

1. Rust ticker thread wakes every 500ms
2. Polls: sysinfo (CPU/RAM/disk/net) + nvml-wrapper (GPU) + 
   LHM sidecar stdout (voltages/fans/temps)
3. Serializes full SensorSnapshot struct to JSON
4. Emits Tauri event: "sensor-tick" with payload
5. Svelte store listener updates all reactive stores
6. All components auto-update via Svelte reactivity
7. History ring buffer appends new point, drops oldest (max 120 points = 60s)
8. Canvas WaveGraph reads ring buffer on each requestAnimationFrame

SensorSnapshot TypeScript type (generate this fully):
  cpu: { usage_total, usage_per_core[], freq_per_core[], 
         package_power_w, vcore_v, package_temp_c, core_temps_c[], tdp_pct }
  gpu: { utilization_pct, mem_utilization_pct, core_clock_mhz, mem_clock_mhz,
         vram_used_mb, vram_total_mb, temp_c, power_w, power_limit_w, 
         voltage_mv, fan_rpm, fan_pct, name, driver_version }
  memory: { used_gb, available_gb, total_gb, speed_mhz, dram_voltage_v }
  disks: [{ name, read_mbps, write_mbps, temp_c, health_pct, model, kind }]
  network: [{ name, upload_mbps, download_mbps, total_sent_gb, total_recv_gb }]
  voltages: { vcore, soc, dram, v12, v5, v3_3, vbat, gpu_mv, extras: {} }
  temps: { cpu_package, gpu_core, motherboard, nvme[], vrm }
  fans: { cpu_rpm, gpu_rpm, case_fans_rpm[] }
  power: { cpu_package_w, cpu_cores_w, gpu_w, system_estimated_w }
  meta: { timestamp_ms, uptime_seconds, os_version, hostname }

═══════════════════════════════════════════════════════════
LHMBRIGE SIDECAR (.NET)
═══════════════════════════════════════════════════════════

Generate Program.cs that:
  1. References LibreHardwareMonitor NuGet package
  2. Creates Computer object with all sensors enabled
  3. Polls all hardware sensors every 500ms
  4. Serializes to JSON matching the voltages/temps/fans schema above
  5. Writes one JSON line to stdout per tick
  6. Tauri Rust backend reads sidecar stdout via shell sidecar API

═══════════════════════════════════════════════════════════
OUTPUT INSTRUCTIONS
═══════════════════════════════════════════════════════════

Output EVERY file completely — no truncation, no "// ... rest of implementation".
Output files in this order:
1. Cargo.toml
2. tauri.conf.json  
3. src-tauri/src/main.rs
4. src-tauri/src/lib.rs
5. All hardware/*.rs files (cpu, gpu, memory, disk, network, temps, power, sensors)
6. monitor/ticker.rs
7. commands/snapshot.rs + history.rs
8. sidecar/Program.cs
9. package.json + vite.config.ts + svelte.config.js
10. src/lib/tauri.ts + store.ts + history.ts + theme.ts
11. All Svelte components (gauges, graphs, cards, panels) — complete code
12. index.html + app.svelte + main.ts

After all files, output:
  - Step-by-step build instructions (install Rust, Node, .NET SDK, Tauri CLI)
  - How to run in dev mode
  - How to build the final .exe installer
  - How to enable admin privileges in the manifest

Do not summarize. Do not skip files. Output production-ready code throughout.