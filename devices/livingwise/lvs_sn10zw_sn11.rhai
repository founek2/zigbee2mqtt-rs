// LivingWise LVS-SN10ZW_SN11 — Occupancy sensor
// Port of the zigbee-herdsman-converters definition (src/devices/livingwise.ts, "LVS-SN10ZW_SN11").

device(#{
    zigbee_model: ["895a2d80097f4ae2b2d40500d5e03dcc", "700ae5aab3414ec09c1872efe7b8755a"],
    model: "LVS-SN10ZW_SN11",
    vendor: "LivingWise",
    description: "Occupancy sensor",

    exposes: [
        e::battery(),
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::battery(), fz::ias_occupancy_alarm_1_with_timeout()],
});
