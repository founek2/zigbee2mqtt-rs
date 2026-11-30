// Linkind ZL00030014 — Zigbee LED 4.8W GU10 bulb, dimmable & tunable
// Port of the zigbee-herdsman-converters definition (src/devices/linkind.ts, "ZL00030014").

device(#{
    zigbee_model: ["ZBT-CCTLight-M3500107"],
    model: "ZL00030014",
    vendor: "Linkind",
    description: "Zigbee LED 4.8W GU10 bulb, dimmable & tunable",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
