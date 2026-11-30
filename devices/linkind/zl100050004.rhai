// Linkind ZL100050004 — Zigbee LED 7.4W BR30 bulb E26, dimmable & tunable
// Port of the zigbee-herdsman-converters definition (src/devices/linkind.ts, "ZL100050004").

device(#{
    zigbee_model: ["ZBT-CCTLight-BR300107"],
    model: "ZL100050004",
    vendor: "Linkind",
    description: "Zigbee LED 7.4W BR30 bulb E26, dimmable & tunable",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
