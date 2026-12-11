// Nyce NCZ-3043-HA — Ceiling motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/nyce.ts, "NCZ-3043-HA").

device(#{
    zigbee_model: ["3043"],
    model: "NCZ-3043-HA",
    vendor: "Nyce",
    description: "Ceiling motion sensor",

    exposes: [
        e::occupancy(),
        e::humidity(),
        e::temperature(),
        e::battery(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::occupancy(), fz::humidity(), fz::temperature(), fz::battery(), fz::ias_occupancy_alarm_2()],
});
