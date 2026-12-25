// VAV VAV-256215-MOD1 — Pilot wire heating module
// Port of the zigbee-herdsman-converters definition (src/devices/vav.ts, "VAV-256215-MOD1").

device(#{
    zigbee_model: ["VAV-256215-MOD1"],
    model: "VAV-256215-MOD1",
    vendor: "VAV",
    description: "Pilot wire heating module",
    ota: true,

    extend: [
        on_off(#{ power_on_behavior: true }),
        electricity_meter(#{ cluster: "metering" }),
        custom_cluster("customClusterNodOnPilotWire", 64512, #{ "mode": #{ id: 0, type: 32, write: true, max: 255 } }, #{ manufacturer_code: 4747, commands: #{ "setMode": #{ id: 0, parameters: [#{ "name": "mode", "type": 32, "max": 255 }] } } }),
        nodon::pilot_wire(true),
    ],
});
