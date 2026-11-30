// Tuya TS0504B — Zigbee RGBW light
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0504B").

device(#{
    zigbee_model: ["TS0504B"],
    model: "TS0504B",
    vendor: "Tuya",
    description: "Zigbee RGBW light",
    to_zigbee: [tuya::tz_ts0504b_color()],

    extend: [
        tuya::light(#{ color_temp: #{ range: [454, 500], startup: false }, color: true }),
    ],
});
