// SMaBiT (Bitron Video) AV2010/21C — Ultra-flat magnetic contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/bitron.ts, "AV2010/21C").

device(#{
    zigbee_model: ["AV2010/21C", "902010/21C"],
    model: "AV2010/21C",
    vendor: "SMaBiT (Bitron Video)",
    description: "Ultra-flat magnetic contact sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1()],
});
