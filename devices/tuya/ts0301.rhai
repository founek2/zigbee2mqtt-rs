// Tuya TS0301 — Cover
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0301").

device(#{
    zigbee_model: ["TS0301"],
    model: "TS0301",
    vendor: "Tuya",
    description: "Cover",
    white_label: [
        #{ vendor: "Yookee", model: "D10110_1", description: "Smart blind", fingerprint: [#{ manufacturer_name: "_TZE200_9caxna4s" }] },
    ],

    extend: [
        battery(),
        window_covering(#{ controls: ["lift"] }),
    ],
});
