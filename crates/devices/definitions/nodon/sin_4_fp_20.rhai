// NodOn SIN-4-FP-20 — Pilot wire heating module
// Port of the zigbee-herdsman-converters definition (src/devices/nodon.ts, "SIN-4-FP-20").

device(#{
    zigbee_model: ["SIN-4-FP-20"],
    model: "SIN-4-FP-20",
    vendor: "NodOn",
    description: "Pilot wire heating module",
    ota: true,
    endpoints: #{ "default": 1 },

    extend: [
        on_off(#{ power_on_behavior: true }),
        electricity_meter(#{ cluster: "metering" }),
        custom_cluster("customClusterNodOnPilotWire", 64512, #{ "mode": #{ id: 0, type: 32, write: true, max: 255 } }, #{ manufacturer_code: 4747, commands: #{ "setMode": #{ id: 0, parameters: [#{ "name": "mode", "type": 32, "max": 255 }] } } }),
        nodon::pilot_wire(true),
    ],
});
