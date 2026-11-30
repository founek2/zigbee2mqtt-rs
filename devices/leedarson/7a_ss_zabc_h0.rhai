// Leedarson 7A-SS-ZABC-H0 — 4-in-1-Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/leedarson.ts, "7A-SS-ZABC-H0").

device(#{
    zigbee_model: ["ZB-SMART-PIRTH-V1"],
    model: "7A-SS-ZABC-H0",
    vendor: "Leedarson",
    description: "4-in-1-Sensor",

    exposes: [
        e::battery(),
        e::occupancy(),
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [fz::battery(), fz::ias_occupancy_alarm_1(), fz::temperature(), fz::humidity()],

    extend: [
        illuminance(),
    ],
});
