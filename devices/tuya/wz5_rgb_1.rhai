// Tuya WZ5_rgb_1 — Zigbee & RF 5 in 1 LED controller (RGB mode)
// Port of the zigbee-herdsman-converters definition (src/devices/skydance.ts, "WZ5_rgb_1").

device(#{
    fingerprint: [
        #{ model_id: "TS0503B", manufacturer_name: "_TZB210_zdvrsts8" },
    ],
    model: "WZ5_rgb_1",
    vendor: "Tuya",
    description: "Zigbee & RF 5 in 1 LED controller (RGB mode)",

    extend: [
        tuya::light(#{ color: #{ modes: ["hs", "xy"] } }),
    ],
});
