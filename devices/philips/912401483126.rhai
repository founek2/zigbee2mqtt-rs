// Philips 912401483126 — Signify rectangle panel light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "912401483126").

device(#{
    zigbee_model: ["Xi InterAct"],
    model: "912401483126",
    vendor: "Philips",
    description: "Signify rectangle panel light",

    extend: [
        light(#{ color_temp: #{ range: [150, 500] } }),
        identify(),
    ],
});
