// Linkind ZL1000400-CCT-EU-2-V1A02 — Zigbee LED 5.4W C35 bulb E14, dimmable & tunable
// Port of the zigbee-herdsman-converters definition (src/devices/linkind.ts, "ZL1000400-CCT-EU-2-V1A02").

device(#{
    zigbee_model: ["ZBT-CCTLight-C4700107"],
    model: "ZL1000400-CCT-EU-2-V1A02",
    vendor: "Linkind",
    description: "Zigbee LED 5.4W C35 bulb E14, dimmable & tunable",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
