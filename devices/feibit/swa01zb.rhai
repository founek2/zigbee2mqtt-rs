// Feibit SWA01ZB — Water leakage sensor
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "SWA01ZB").

device(#{
    zigbee_model: ["FNB56-WTS05FB2.0", "FNB56-WTS05FB2.4"],
    model: "SWA01ZB",
    vendor: "Feibit",
    description: "Water leakage sensor",

    exposes: [
        e::water_leak(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1(), fz::battery()],
});
