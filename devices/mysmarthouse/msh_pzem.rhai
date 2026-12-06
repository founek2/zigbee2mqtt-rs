// MySmartHouse msh.pzem — MSH 100A AC DIN Power Meter
// Port of the zigbee-herdsman-converters definition (src/devices/msh.ts, "msh.pzem").

device(#{
    zigbee_model: ["msh.pzem"],
    model: "msh.pzem",
    vendor: "MySmartHouse",
    description: "MSH 100A AC DIN Power Meter",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3]] }),
        electricity_meter(#{ endpoint_names: ["l2"], electrical_measurement_type: "ac", energy: #{ divisor: 1 }, ac_frequency: true, power_factor: true, configure_reporting: false }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 100 }, description: "Temperature of the CPU", unit: "°C", scale: 100, access: "STATE", endpoint_names: ["l1"], label: "CPU Temperature" }),
        numeric(#{ name: "l3", attribute: "presentValue", cluster: "genAnalogInput", endpoint_names: ["l3"], access: "STATE", label: "Uptime", description: "Uptime (seconds)", unit: "s", reporting: #{ min: 1, max: 10, change: 10 } }),
    ],
});
