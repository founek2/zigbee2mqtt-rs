// Tuya TS1101_dimmer_module_1ch — Zigbee dimmer module 1 channel
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS1101_dimmer_module_1ch").

device(#{
    fingerprint: [
        #{ model_id: "TS1101", manufacturer_name: "_TZ3000_xfs39dbf" },
    ],
    model: "TS1101_dimmer_module_1ch",
    vendor: "Tuya",
    description: "Zigbee dimmer module 1 channel",

    extend: [
        tuya::light(#{ min_brightness: "attribute" }),
    ],
});
