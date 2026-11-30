// LELLKI CM001 — Circuit switch
// Port of the zigbee-herdsman-converters definition (src/devices/lellki.ts, "CM001").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_twqctvna" },
    ],
    model: "CM001",
    vendor: "LELLKI",
    description: "Circuit switch",

    extend: [
        on_off(),
    ],
});
