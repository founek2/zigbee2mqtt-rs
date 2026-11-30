// Sercomm SZ-WTD03 — Water leak detector
// Port of the zigbee-herdsman-converters definition (src/devices/sercomm.ts, "SZ-WTD03").

device(#{
    zigbee_model: ["SZ-WTD03"],
    model: "SZ-WTD03",
    vendor: "Sercomm",
    description: "Water leak detector",

    exposes: [
        e::water_leak(),
        e::battery_low(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1(), fz::battery()],
});
