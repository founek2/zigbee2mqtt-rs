// Tuya RH3040 — PIR sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "RH3040").

device(#{
    zigbee_model: ["RH3040"],
    model: "RH3040",
    vendor: "Tuya",
    description: "PIR sensor",
    white_label: [
        #{ vendor: "Samotech", model: "SM301Z" },
        #{ vendor: "Nedis", model: "ZBSM10WT" },
    ],

    exposes: [
        e::battery(),
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::battery(), fz::ias_occupancy_alarm_1()],
});
