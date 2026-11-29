// Tuya TS0501A — Zigbee light
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0501A").

device(#{
    zigbee_model: ["TS0501A"],
    model: "TS0501A",
    vendor: "Tuya",
    description: "Zigbee light",
    white_label: [
        #{ vendor: "Lidl", model: "HG06463A", description: "Livarno Lux E27 ST64 filament bulb", fingerprint: [#{ manufacturer_name: "_TZ3000_j2w1dw29" }] },
        #{ vendor: "Lidl", model: "HG06463B", description: "Livarno Lux E27 G95 filament bulb", fingerprint: [#{ manufacturer_name: "_TZ3000_nosnx7im" }] },
        #{ vendor: "Lidl", model: "HG06462A", description: "Livarno Lux E27 A60 filament bulb", fingerprint: [#{ manufacturer_name: "_TZ3000_7dcddnye" }, #{ manufacturer_name: "_TZ3000_nbnmw9nc" }] },
    ],

    extend: [
        tuya::light(),
    ],
});
