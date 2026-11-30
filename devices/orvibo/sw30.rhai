// ORVIBO SW30 — Water leakage sensor
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "SW30").

device(#{
    zigbee_model: ["b7e305eb329f497384e966fe3fb0ac69", "52debf035a1b4a66af56415474646c02", "MultIR", "ZL1-EN"],
    model: "SW30",
    vendor: "ORVIBO",
    description: "Water leakage sensor",

    exposes: [
        e::water_leak(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1()],
});
