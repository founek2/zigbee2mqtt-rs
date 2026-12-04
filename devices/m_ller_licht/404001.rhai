// Müller Licht 404001 — LED bulb E27 806 lumen, dimmable
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "404001").

device(#{
    fingerprint: [
        #{ model_id: "ZBT-DimmableLight", manufacturer_name: "MLI" },
    ],
    model: "404001",
    vendor: "Müller Licht",
    description: "LED bulb E27 806 lumen, dimmable",

    extend: [
        muller_licht_light(),
    ],
});
