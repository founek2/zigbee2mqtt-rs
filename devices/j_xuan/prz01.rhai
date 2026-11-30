// J.XUAN PRZ01 — Human body movement sensor
// Port of the zigbee-herdsman-converters definition (src/devices/jxuan.ts, "PRZ01").

device(#{
    zigbee_model: ["wall pir"],
    model: "PRZ01",
    vendor: "J.XUAN",
    description: "Human body movement sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1_with_timeout(), fz::battery()],
});
