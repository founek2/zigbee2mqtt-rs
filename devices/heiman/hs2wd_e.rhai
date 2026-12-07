// Heiman HS2WD-E — Smart siren
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS2WD-E").

device(#{
    zigbee_model: ["WarningDevice", "WarningDevice-EF-3.0"],
    fingerprint: [
        #{ model_id: "TS0216", manufacturer_name: "_TYZB01_8scntis1" },
        #{ model_id: "TS0216", manufacturer_name: "_TYZB01_4obovpbi" },
    ],
    model: "HS2WD-E",
    vendor: "Heiman",
    description: "Smart siren",
    disable_default_response: true,

    extend: [
        battery(),
        extend(#{ exposes: [
            e::numeric("max_duration", access::ALL).with_unit("s").with_value_min(0).with_value_max(65534).with_description("Max duration of Siren").with_category("config"),
            e::warning().remove_feature("level").remove_feature("strobe_level").remove_feature("mode")
                .with_feature(e::enum_("mode", access::SET, ["stop", "emergency"]).with_description("Mode of the warning (sound effect)")),
        ] }),
        converters(ias_warning(#{ max_duration: true })),
    ],
});
