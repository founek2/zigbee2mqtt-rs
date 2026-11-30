// Paulmann 501.22 — White E27 LED bulb, dimmable
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "501.22").

device(#{
    fingerprint: [
        #{ model_id: "Dimmable Light", manufacturer_name: "Paulmann lamp" },
        #{ model_id: "Dimmable Light ", manufacturer_name: "Paulmann lamp " },
    ],
    model: "501.22",
    vendor: "Paulmann",
    description: "White E27 LED bulb, dimmable",

    extend: [
        light(),
    ],
});
