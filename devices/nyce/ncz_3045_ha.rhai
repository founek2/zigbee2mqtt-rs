// Nyce NCZ-3045-HA — Curtain motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/nyce.ts, "NCZ-3045-HA").

device(#{
    zigbee_model: ["3045"],
    model: "NCZ-3045-HA",
    vendor: "Nyce",
    description: "Curtain motion sensor",

    exposes: [
        e::occupancy(),
        e::humidity(),
        e::temperature(),
        e::battery(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::occupancy(), fz::humidity(), fz::temperature(), fz::battery(#{ dont_divide_percentage: true }), fz::ias_occupancy_alarm_2()],
});
