// MySmartHouse msh.ina226 — MSH 9-26V, 5A DC Power Meter
// Port of the zigbee-herdsman-converters definition (src/devices/msh.ts, "msh.ina226").

device(#{
    zigbee_model: ["msh.ina226"],
    model: "msh.ina226",
    vendor: "MySmartHouse",
    description: "MSH 9-26V, 5A DC Power Meter",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        electricity_meter(#{ endpoint_names: ["l2"], electrical_measurement_type: "dc", voltage: #{ divisor: 100 }, current: #{ divisor: 1000 }, power: #{ divisor: 10 }, energy: false, configure_reporting: false }),
        numeric(#{ name: "l4", attribute: "presentValue", cluster: "genAnalogInput", endpoint_names: ["l4"], access: "STATE", label: "Uptime", description: "Uptime (seconds)", unit: "s", reporting: #{ min: 1, max: 10, change: 10 } }),
    ],
});
