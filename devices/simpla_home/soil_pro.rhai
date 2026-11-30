// Simpla Home Soil Pro — Soil Pro
// Port of the zigbee-herdsman-converters definition (src/devices/simpla_home.ts, "Soil Pro").

device(#{
    zigbee_model: ["Soil Pro"],
    model: "Soil Pro",
    vendor: "Simpla Home",
    description: "Soil Pro",
    ota: true,
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["z1_top", 2], ["z2_bottom", 3]] }),
        identify(),
        temperature(#{ reporting: #{ min: 5, max: 14400, change: 10 } }),
        numeric(#{ name: "soil_moisture", cluster: "msSoilMoisture", attribute: "measuredValue", reporting: #{ min: 5, max: 14400, change: 100 }, description: "Soil Moisture of Zone 1 (Top Zone)", unit: "%", scale: 100, access: "STATE_GET", endpoint_names: ["z1_top"] }),
        numeric(#{ name: "soil_moisture", cluster: "msSoilMoisture", attribute: "measuredValue", reporting: #{ min: 5, max: 14400, change: 100 }, description: "Soil Moisture of Zone 2 (Bottom Zone)", unit: "%", scale: 100, access: "STATE_GET", endpoint_names: ["z2_bottom"] }),
        battery(),
        numeric(#{ name: "measurement_interval", access: "ALL", unit: "s", cluster: "genAnalogOutput", attribute: "presentValue", scale: 1, value_min: 5, value_max: 14400, description: "Defines how often the device performs measurements", reporting: #{ min: 5, max: 14400, change: 100 }, entity_category: "config" }),
        binary(#{ name: "linear_mode", cluster: "genBinaryOutput", attribute: "presentValue", description: "Soil moisture measurement mode: Volumetric Water Content (VWC) (0-45 %) or linear (0-100 %)", value_on: ["linear", 1], value_off: ["VWC", 0], access: "ALL", entity_category: "config" }),
        illuminance(#{ reporting: #{ min: 5, max: 14400, change: 5 } }),
    ],
});
