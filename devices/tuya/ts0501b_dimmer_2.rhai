// Tuya TS0501B_dimmer_2 — Zigbee dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0501B_dimmer_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0501B", manufacturer_name: "_TZB210_g01ie5wu" },
    ],
    model: "TS0501B_dimmer_2",
    vendor: "Tuya",
    description: "Zigbee dimmer",

    extend: [
        tuya::light(#{ min_brightness: "command", effect: false }),
    ],
});
