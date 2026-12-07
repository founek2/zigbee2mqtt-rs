// Bacchus Mercury_3ph_Counter — Zigbee Mercury 3 Phase electricity meter
// Port of the zigbee-herdsman-converters definition (src/devices/bacchus.ts, "Mercury_3ph_Counter").

import "local";

device(#{
    zigbee_model: ["Mercury_3ph_Counter"],
    model: "Mercury_3ph_Counter",
    vendor: "Bacchus",
    description: "Zigbee Mercury 3 Phase electricity meter",

    extend: [
        electricity_meter(#{ cluster: "electrical", electrical_measurement_type: "ac", voltage: #{ min: 0, max: 30, change: 1 }, current: #{ min: 0, max: 30, change: 1 }, power: #{ min: 0, max: 30, change: 1 }, three_phase: true }),
        local::energy(#{ name: "energy_t1", unit: "kWh", cluster: "seMetering", attribute: "currentTier1SummDelivered", description: "Energy on tariff 1", access: "STATE_GET", scale: 1000, precision: 3, reporting: #{ min: 0, max: 30, change: 1 } }),
        local::energy(#{ name: "energy_t2", unit: "kWh", cluster: "seMetering", attribute: "currentTier2SummDelivered", description: "Energy on tariff 2", access: "STATE_GET", scale: 1000, precision: 3, reporting: #{ min: 0, max: 30, change: 1 } }),
        local::energy(#{ name: "energy_t3", unit: "kWh", cluster: "seMetering", attribute: "currentTier3SummDelivered", description: "Energy on tariff 3", access: "STATE_GET", scale: 1000, precision: 3, reporting: #{ min: 0, max: 30, change: 1 } }),
        local::energy(#{ name: "energy_t4", unit: "kWh", cluster: "seMetering", attribute: "currentTier4SummDelivered", description: "Energy on tariff 4", access: "STATE_GET", scale: 1000, precision: 3, reporting: #{ min: 0, max: 30, change: 1 } }),
        local::energy(#{ name: "energy_all", unit: "kWh", cluster: "seMetering", attribute: "currentSummDelivered", description: "Energy on all tariffs", access: "STATE_GET", scale: 1000, precision: 3, reporting: #{ min: 0, max: 30, change: 1 } }),
        numeric(#{ name: "measurement_period", unit: "sec", value_min: 10, value_max: 600, cluster: "seMetering", attribute: #{ id: 61442, type: 33 }, description: "Measurement Period", access: "ALL" }),
        numeric(#{ name: "device_address", cluster: "seMetering", attribute: #{ id: 61441, type: 35 }, description: "Device Address", access: "ALL", value_min: 0, value_max: 99999999 }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 0, max: 3600, change: 0 }, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE_GET", precision: 2 }),
    ],

    configure: [
        zcl::read("seMetering", [0xf001, 0xf002], #{ endpoint: 2 }),
    ],
});
