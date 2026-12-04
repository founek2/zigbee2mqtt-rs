// Müller Licht 404023 — LED bulb E27 470 lumen, dimmable, clear
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "404023").

device(#{
    zigbee_model: ["ZBT-DIMLight-A4700001"],
    model: "404023",
    vendor: "Müller Licht",
    description: "LED bulb E27 470 lumen, dimmable, clear",

    extend: [
        muller_licht_light(),
    ],
});
