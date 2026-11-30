// Hommyn WS-20-Z — Water leakage sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hommyn.ts, "WS-20-Z").

device(#{
    zigbee_model: ["2f077707a13f4120846e0775df7e2efe"],
    model: "WS-20-Z",
    vendor: "Hommyn",
    description: "Water leakage sensor",

    exposes: [
        e::water_leak(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1()],
});
