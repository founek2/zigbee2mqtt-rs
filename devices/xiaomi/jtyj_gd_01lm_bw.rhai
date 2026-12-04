// Xiaomi JTYJ-GD-01LM/BW — Mijia Honeywell smoke detector
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.sensor_smoke").
// herdsman waits up to 35 s for the answer to a sensitivity / self-test write; here the usual
// request timeout applies.

device(#{
    zigbee_model: ["lumi.sensor_smoke"],
    model: "JTYJ-GD-01LM/BW",
    vendor: "Xiaomi",
    description: "Mijia Honeywell smoke detector",
    white_label: [#{ vendor: "Xiaomi", model: "YTC4020RT" }],

    from_zigbee: [
        lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
        lumi::fz_smoke(),
    ],
    to_zigbee: [lumi::tz_sensitivity(), lumi::tz_selftest()],
    exposes: [
        e::smoke(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
        e::enum_("sensitivity", access::STATE_SET, ["low", "medium", "high"]),
        e::numeric("smoke_density", access::STATE),
        e::enum_("selftest", access::SET, [""]),
        e::battery_voltage(),
        e::binary("test", access::STATE, true, false).with_description("Test mode activated"),
        e::device_temperature(),
        e::power_outage_count(false),
    ],

    extend: [quirk_checkin_interval("1_HOUR")],
});
