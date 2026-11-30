// Frient SMRZB-153 — Smart Cable - Power switch with power measurement
// Port of the zigbee-herdsman-converters definition (src/devices/frient.ts, "SMRZB-153").

device(#{
    zigbee_model: ["SMRZB-153"],
    model: "SMRZB-153",
    vendor: "Frient",
    description: "Smart Cable - Power switch with power measurement",
    ota: true,
    endpoints: #{ "default": 2 },

    extend: [
        on_off(#{ configure_reporting: false }),
        electricity_meter(),
    ],
});
