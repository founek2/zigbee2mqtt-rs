// DIYRuZ DIYRuZ_R4_5 — DiY 4 Relays + 4 switches + 1 buzzer
// Port of the zigbee-herdsman-converters definition (src/devices/diyruz.ts, "DIYRuZ_R4_5").

device(#{
    zigbee_model: ["DIYRuZ_R4_5"],
    model: "DIYRuZ_R4_5",
    vendor: "DIYRuZ",
    description: "DiY 4 Relays + 4 switches + 1 buzzer",

    extend: [
        device_endpoints(#{ endpoints: [["bottom_left", 1], ["bottom_right", 2], ["top_left", 3], ["top_right", 4], ["center", 5]] }),
        on_off(#{ endpoint_names: ["bottom_left", "bottom_right", "top_left", "top_right", "center"] }),
    ],
});
