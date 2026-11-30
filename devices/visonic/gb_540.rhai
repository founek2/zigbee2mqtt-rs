// Visonic GB-540 — Glass break detector
// Port of the zigbee-herdsman-converters definition (src/devices/visonic.ts, "GB-540").

device(#{
    zigbee_model: ["GB-540"],
    model: "GB-540",
    vendor: "Visonic",
    description: "Glass break detector",

    exposes: [
        e::binary("vibration", access::STATE, true, false).with_description("Indicates whether the device detected vibration"),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_vibration_alarm_1()],
});
