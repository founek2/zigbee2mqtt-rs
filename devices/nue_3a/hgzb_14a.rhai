// Nue / 3A HGZB-14A — Water leakage sensor
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-14A").

device(#{
    zigbee_model: ["FB56-WTS04HM1.1"],
    model: "HGZB-14A",
    vendor: "Nue / 3A",
    description: "Water leakage sensor",

    exposes: [
        e::water_leak(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1(), fz::battery()],
});
