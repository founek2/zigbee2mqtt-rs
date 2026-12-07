// Heiman HS2WD-EF — Smart siren
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS2WD-EF").

device(#{
    zigbee_model: ["WarningDevice-EFA1-3.0"],
    model: "HS2WD-EF",
    vendor: "Heiman",
    description: "Smart siren",
    disable_default_response: true,
    ota: true,

    extend: [
        battery(),
        extend(#{ exposes: [
            e::numeric("max_duration", access::ALL).with_unit("s").with_value_min(0).with_value_max(1800).with_description("Max duration of Siren").with_category("config"),
            e::warning().remove_feature("strobe_level").remove_feature("mode")
                .with_feature(e::enum_("mode", access::SET, ["stop", "burglar", "fire", "emergency"]).with_description("Mode of the warning(sound effect)")),
        ] }),
        converters(ias_warning(#{ max_duration: true })),
    ],
});
