// AOYAN AY-601ZL — 1 gang switch module - without neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "AY-601ZL").

device(#{
    zigbee_model: ["AY-601ZL", "AY-801ZL"],
    model: "AY-601ZL",
    vendor: "AOYAN",
    description: "1 gang switch module - without neutral wire",
    white_label: [
        #{ vendor: "AOYAN", model: "AY-801ZL", description: "1 gang switch module - without neutral wire", fingerprint: [#{ model_id: "AY-801ZL" }] },
    ],

    extend: [
        tuya::base(),
        tuya::on_off(#{ backlight_mode_off_normal_inverted: true, on_off_countdown: true }),
        force_power_source("Mains (single phase)"),
    ],
});
