// Tuya CK-BL702-AL-01(7008_Z102LG01-1) — Zigbee LED bulb
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "CK-BL702-AL-01(7008_Z102LG01-1)").

device(#{
    zigbee_model: ["CK-BL702-AL-01(7008_Z102LG01-1)", "CK-BL702-AL-02(7008)-1"],
    model: "CK-BL702-AL-01(7008_Z102LG01-1)",
    vendor: "Tuya",
    description: "Zigbee LED bulb",

    exposes: [
        e::enum_("power_on_behavior", access::ALL, ["off", "on", "toggle", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
    ],

    from_zigbee: [fz::power_on_behavior()],
    to_zigbee: [tz::power_on_behavior()],

    extend: [
        tuya::base(),
        tuya::light(#{ color_temp: #{ range: [142, 500] }, color: true, move_to_level_with_on_off_disable: true, no_off_transition_when_off: true }),
    ],
});
