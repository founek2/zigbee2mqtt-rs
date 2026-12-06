// SMaBiT (Bitron Video) AV2010/24 — Optical smoke detector (hardware version v1)
// Port of the zigbee-herdsman-converters definition (src/devices/bitron.ts, "AV2010/24").

device(#{
    zigbee_model: ["AV2010/24", "902010/24"],
    model: "AV2010/24",
    vendor: "SMaBiT (Bitron Video)",
    description: "Optical smoke detector (hardware version v1)",

    exposes: [
        e::smoke(),
        e::battery_low(),
        e::tamper(),
        e::composite("warning", "warning", access::SET).with_feature(e::enum_("mode", access::SET, ["stop", "burglar", "fire", "emergency", "police_panic", "fire_panic", "emergency_panic"]).with_description("Mode of the warning (sound effect)")).with_feature(e::enum_("level", access::SET, ["low", "medium", "high", "very_high"]).with_description("Sound level")).with_feature(e::enum_("strobe_level", access::SET, ["low", "medium", "high", "very_high"]).with_description("Intensity of the strobe")).with_feature(e::binary("strobe", access::SET, true, false).with_description("Turn on/off the strobe (light) during warning")).with_feature(e::numeric("strobe_duty_cycle", access::SET).with_description("Length of the flash cycle").with_value_min(0).with_value_max(10)).with_feature(e::numeric("duration", access::SET).with_unit("s").with_description("Duration in seconds of the alarm")),
    ],

    from_zigbee: [fz::ias_smoke_alarm_1()],
    to_zigbee: [tz::warning()],
});
