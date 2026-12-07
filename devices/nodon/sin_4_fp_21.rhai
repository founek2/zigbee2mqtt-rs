// NodOn SIN-4-FP-21 — Pilot wire heating module
// Port of the zigbee-herdsman-converters definition (src/devices/nodon.ts, "SIN-4-FP-21").
// The commands of the custom cluster customClusterNodOnPilotWire (setMode) are left out: nothing in the definition uses them.

import "local";

device(#{
    zigbee_model: ["SIN-4-FP-21"],
    model: "SIN-4-FP-21",
    vendor: "NodOn",
    description: "Pilot wire heating module",
    ota: true,
    endpoints: #{ "default": 1 },

    extend: [
        on_off(#{ power_on_behavior: true }),
        electricity_meter(#{ cluster: "metering" }),
        custom_cluster("customClusterNodOnPilotWire", 64512, #{ "mode": #{ id: 0, type: 32 } }, #{ manufacturer_code: 4747 }),
        local::pilot_wire(true),
    ],
});
