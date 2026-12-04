// Müller Licht MDGARD401 — tint Flores Gen2 garden light
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "MDGARD401").

device(#{
    fingerprint: [
        #{ manufacturer_name: "MLI", model_id: "Garden light" },
    ],
    model: "MDGARD401",
    vendor: "Müller Licht",
    description: "tint Flores Gen2 garden light",

    extend: [
        muller_licht_light(#{ color_temp: #{ range: [153, 555] }, color: #{ modes: ["xy", "hs"] }, effect: false, power_on_behavior: false }),
    ],
});
