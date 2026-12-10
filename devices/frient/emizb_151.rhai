// Frient EMIZB-151 — Electricity Meter Interface 2 P1
// Port of the zigbee-herdsman-converters definition (src/devices/frient.ts, "EMIZB-151").

device(#{
    zigbee_model: ["EMIZB-151"],
    model: "EMIZB-151",
    vendor: "Frient",
    description: "Electricity Meter Interface 2 P1",
    ota: true,
    endpoints: #{ "default": 2 },

    extend: [
        electricity_meter(#{ three_phase: true, produced_energy: true, tariffs: true }),
    ],
});
