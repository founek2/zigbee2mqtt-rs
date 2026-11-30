// Linkind ZL1000100-CCT-US-V1A02 — Zigbee LED 9W A19 bulb, dimmable & tunable
// Port of the zigbee-herdsman-converters definition (src/devices/linkind.ts, "ZL1000100-CCT-US-V1A02").

device(#{
    zigbee_model: ["ZBT-CCTLight-D0106", "ZBT-CCTLight-GLS0108", "ZBT-CCTLight-GLS0109"],
    model: "ZL1000100-CCT-US-V1A02",
    vendor: "Linkind",
    description: "Zigbee LED 9W A19 bulb, dimmable & tunable",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
