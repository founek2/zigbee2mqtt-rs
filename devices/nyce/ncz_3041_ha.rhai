// Nyce NCZ-3041-HA — Wall motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/nyce.ts, "NCZ-3041-HA").

device(#{
    zigbee_model: ["3041"],
    model: "NCZ-3041-HA",
    vendor: "Nyce",
    description: "Wall motion sensor",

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
