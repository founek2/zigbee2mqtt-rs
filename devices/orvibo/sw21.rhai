// ORVIBO SW21 — Water leakage sensor
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "SW21").

device(#{
    zigbee_model: ["da2edf1ded0d44e1815d06f45ce02029"],
    model: "SW21",
    vendor: "ORVIBO",
    description: "Water leakage sensor",

    exposes: [
        e::water_leak(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1()],
});
