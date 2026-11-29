// Tuya TS0503B — Zigbee RGB light
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0503B").

device(#{
    zigbee_model: ["TS0503B"],
    model: "TS0503B",
    vendor: "Tuya",
    description: "Zigbee RGB light",
    white_label: [
        #{ vendor: "BTF-Lighting", model: "C03Z" },
        #{ vendor: "MiBoxer", model: "FUT037Z", description: "RGB led controller", fingerprint: [#{ manufacturer_name: "_TZ3210_778drfdt" }] },
    ],

    extend: [
        tuya::light(#{ color: true }),
    ],
});
