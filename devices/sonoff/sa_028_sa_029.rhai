// SONOFF SA-028/SA-029 — Smart Plug
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["SA-029-1", "SA-028-1"],
    model: "SA-028/SA-029",
    vendor: "SONOFF",
    description: "Smart Plug",
    extend: [on_off(), force_power_source("Mains (single phase)")],
});
