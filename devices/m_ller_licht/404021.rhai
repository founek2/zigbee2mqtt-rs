// Müller Licht 404021 — Tint smart switch
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "404021").

device(#{
    fingerprint: [
        #{ manufacturer_name: "MLI", model_id: "tint Smart Switch" },
        #{ manufacturer_name: "MLI\u0000", model_id: "switch01\u0000" },
    ],
    model: "404021",
    vendor: "Müller Licht",
    description: "Tint smart switch",

    extend: [
        on_off(),
    ],
});
