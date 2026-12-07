// NodOn FPS-4-1-00 — Electrical heating actuator
// Port of the zigbee-herdsman-converters definition (src/devices/nodon.ts, "FPS-4-1-00").
// The commands of the custom cluster customClusterNodOnPilotWire (setMode) are left out: nothing in the definition uses them.

import "local";

device(#{
    zigbee_model: ["FPS-4-1-00"],
    model: "FPS-4-1-00",
    vendor: "NodOn",
    description: "Electrical heating actuator",
    ota: true,
    endpoints: #{ "default": 1 },

    extend: [
        on_off(#{ power_on_behavior: true }),
        electricity_meter(#{ cluster: "metering" }),
        temperature(),
        humidity(),
        custom_cluster("customClusterNodOnPilotWire", 64512, #{ "mode": #{ id: 0, type: 32 } }, #{ manufacturer_code: 4747 }),
        local::pilot_wire(true),
    ],
});
