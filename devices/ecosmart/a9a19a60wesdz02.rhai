// EcoSmart A9A19A60WESDZ02 — Tuneable white (A19)
// Port of the zigbee-herdsman-converters definition (src/devices/ecosmart.ts, "A9A19A60WESDZ02").

device(#{
    zigbee_model: ["Ecosmart-ZBT-A19-CCT-Bulb"],
    model: "A9A19A60WESDZ02",
    vendor: "EcoSmart",
    description: "Tuneable white (A19)",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
