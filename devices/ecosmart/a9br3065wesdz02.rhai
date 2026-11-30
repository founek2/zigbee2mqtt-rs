// EcoSmart A9BR3065WESDZ02 — Tuneable white (BR30)
// Port of the zigbee-herdsman-converters definition (src/devices/ecosmart.ts, "A9BR3065WESDZ02").

device(#{
    zigbee_model: ["Ecosmart-ZBT-BR30-CCT-Bulb"],
    model: "A9BR3065WESDZ02",
    vendor: "EcoSmart",
    description: "Tuneable white (BR30)",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
