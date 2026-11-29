// Tuya TS0052 — Zigbee dimmer module 1 channel
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0052").

device(#{
    zigbee_model: ["TS0052"],
    model: "TS0052",
    vendor: "Tuya",
    description: "Zigbee dimmer module 1 channel",
    white_label: [
        #{ vendor: "Tuya", model: "FS-05R", description: "Mini dimmable switch 1 channel", fingerprint: [#{ manufacturer_name: "_TZ3000_mgusv51k" }] },
    ],

    extend: [
        tuya::light(#{ power_on_behavior: true, configure_reporting: true, switch_type: true, min_brightness: "attribute" }),
    ],
});
