// ORVIBO DSZ12060 — Spot light S10
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "DSZ12060").

device(#{
    zigbee_model: ["9ff5a780c5a4470d9087175c71d50f92"],
    model: "DSZ12060",
    vendor: "ORVIBO",
    description: "Spot light S10",

    extend: [
        identify(),
        light(#{ effect: false, color_temp: #{ range: [166, 370] } }),
    ],
});
