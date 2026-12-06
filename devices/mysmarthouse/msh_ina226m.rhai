// MySmartHouse msh.ina226m — MSH 9-26V, 5A DC Power Meter, with CPU temperature support
// Port of the zigbee-herdsman-converters definition (src/devices/msh.ts, "msh.ina226m").

device(#{
    zigbee_model: ["msh.ina226m"],
    model: "msh.ina226m",
    vendor: "MySmartHouse",
    description: "MSH 9-26V, 5A DC Power Meter, with CPU temperature support",

    extend: [
        device_endpoints(#{ endpoints: [["l2", 2], ["l4", 4], ["l5", 5]] }),
        electricity_meter(#{ endpoint_names: ["l2"], electrical_measurement_type: "dc", voltage: #{ divisor: 100 }, current: #{ divisor: 1000 }, power: #{ divisor: 10 }, energy: false, configure_reporting: false }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 100 }, description: "Temperature of the CPU", unit: "°C", scale: 100, access: "STATE", endpoint_names: ["l5"], label: "CPU Temperature" }),
        numeric(#{ name: "l4", attribute: "presentValue", cluster: "genAnalogInput", endpoint_names: ["l4"], access: "STATE", label: "Uptime", description: "Uptime (seconds)", unit: "s", reporting: #{ min: 1, max: 10, change: 10 } }),
    ],
});
