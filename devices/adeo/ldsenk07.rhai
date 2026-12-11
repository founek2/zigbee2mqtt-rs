// ADEO LDSENK07 — ENKI LEXMAN wireless smart outdoor siren
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "LDSENK07").

device(#{
    zigbee_model: ["LDSENK07"],
    model: "LDSENK07",
    vendor: "ADEO",
    description: "ENKI LEXMAN wireless smart outdoor siren",

    exposes: [
        e::composite("warning", "warning", access::SET).with_feature(e::enum_("mode", access::SET, ["stop", "burglar", "fire", "emergency", "police_panic", "fire_panic", "emergency_panic"]).with_description("Mode of the warning (sound effect)")).with_feature(e::enum_("level", access::SET, ["low", "medium", "high", "very_high"]).with_description("Sound level")).with_feature(e::enum_("strobe_level", access::SET, ["low", "medium", "high", "very_high"]).with_description("Intensity of the strobe")).with_feature(e::binary("strobe", access::SET, true, false).with_description("Turn on/off the strobe (light) during warning")).with_feature(e::numeric("strobe_duty_cycle", access::SET).with_description("Length of the flash cycle").with_value_min(0).with_value_max(10)).with_feature(e::numeric("duration", access::SET).with_unit("s").with_description("Duration in seconds of the alarm")),
        e::battery(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::battery(), fz::ias_siren()],
    to_zigbee: [tz::warning()],

    extend: [
        quirk_checkin_interval(0),
    ],

    configure: [
        zcl::unbind_if_bound("genPollCtrl", #{ endpoint: 1 }),
    ],
});
