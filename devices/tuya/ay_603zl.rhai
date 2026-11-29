// AOYAN AY-603ZL — 3 gang switch module - without neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "AY-603ZL").

device(#{
    zigbee_model: ["AY-603ZL", "AY-803ZL"],
    model: "AY-603ZL",
    vendor: "AOYAN",
    description: "3 gang switch module - without neutral wire",
    white_label: [
        #{ vendor: "AOYAN", model: "AY-803ZL", description: "3 gang switch module - without neutral wire", fingerprint: [#{ model_id: "AY-803ZL" }] },
    ],

    extend: [
        tuya::base(),
        device_endpoints(#{ endpoints: [["left", 1], ["center", 2], ["right", 3]] }),
        tuya::on_off(#{ backlight_mode_off_normal_inverted: true, on_off_countdown: true, endpoints: ["left", "center", "right"] }),
        force_power_source("Mains (single phase)"),
    ],
});
