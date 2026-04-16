using System;
using System.Collections.Generic;
using System.Text.Json;
using System.Threading;
using System.Linq;
using LibreHardwareMonitor.Hardware;

namespace lhm_bridge
{
    class Program
    {
        static void Main(string[] args)
        {
            Computer computer = new Computer
            {
                IsCpuEnabled = true,
                IsGpuEnabled = true,
                IsMemoryEnabled = true,
                IsMotherboardEnabled = true,
                IsControllerEnabled = true,
                IsNetworkEnabled = false,
                IsStorageEnabled = false
            };

            computer.Open();
            computer.Accept(new UpdateVisitor());

            while (true)
            {
                var voltages = new Dictionary<string, float>();
                var temps = new Dictionary<string, float>();
                var fans = new Dictionary<string, float>();

                foreach (var hw in computer.Hardware)
                {
                    hw.Update();
                    foreach (var sub in hw.SubHardware) sub.Update();

                    foreach (var sensor in hw.Sensors)
                    {
                        if (!sensor.Value.HasValue) continue;
                        
                        float val = sensor.Value.Value;
                        string id = sensor.Identifier.ToString().ToLower();

                        if (sensor.SensorType == SensorType.Voltage)
                        {
                            voltages[id] = val;
                        }
                        else if (sensor.SensorType == SensorType.Temperature)
                        {
                            temps[id] = val;
                        }
                        else if (sensor.SensorType == SensorType.Fan)
                        {
                            fans[id] = val;
                        }
                    }
                }

                var snapshot = new
                {
                    voltages,
                    temps,
                    fans
                };

                Console.WriteLine(JsonSerializer.Serialize(snapshot));
                Thread.Sleep(500);
            }
        }
    }

    public class UpdateVisitor : IVisitor
    {
        public void VisitComputer(IComputer computer)
        {
            computer.Traverse(this);
        }

        public void VisitHardware(IHardware hardware)
        {
            hardware.Update();
            foreach (IHardware subHardware in hardware.SubHardware) subHardware.Accept(this);
        }

        public void VisitSensor(ISensor sensor) { }
        public void VisitParameter(IParameter parameter) { }
    }
}
