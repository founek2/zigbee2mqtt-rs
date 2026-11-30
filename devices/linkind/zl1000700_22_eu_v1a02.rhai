// Linkind ZL1000700-22-EU-V1A02 — Zigbee A60 led filament, dimmable warm light (2200K), E27. 4.2W, 420lm
// Port of the zigbee-herdsman-converters definition (src/devices/linkind.ts, "ZL1000700-22-EU-V1A02").

device(#{
    zigbee_model: ["ZBT-DIMLight-A4700003"],
    model: "ZL1000700-22-EU-V1A02",
    vendor: "Linkind",
    description: "Zigbee A60 led filament, dimmable warm light (2200K), E27. 4.2W, 420lm",

    extend: [
        light(),
    ],
});
