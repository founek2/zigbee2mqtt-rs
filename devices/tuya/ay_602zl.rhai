// AOYAN AY-602ZL — 2 gang switch module - without neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "AY-602ZL").

device(#{
    zigbee_model: ["AY-602ZL", "AY-802ZL"],
    model: "AY-602ZL",
    vendor: "AOYAN",
    description: "2 gang switch module - without neutral wire",
    white_label: [
        #{ vendor: "AOYAN", model: "AY-802ZL", description: "2 gang switch module - without neutral wire", fingerprint: [#{ model_id: "AY-802ZL" }] },
    ],

    extend: [
        tuya::base(),
        device_endpoints(#{ endpoints: [["left", 1], ["right", 2]] }),
        tuya::on_off(#{ backlight_mode_off_normal_inverted: true, on_off_countdown: true, endpoints: ["left", "right"] }),
        force_power_source("Mains (single phase)"),
    ],
});
