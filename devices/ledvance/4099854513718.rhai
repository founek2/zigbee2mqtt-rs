// LEDVANCE 4099854513718 — PL CMFT 600 ZB P 33W 840 U19
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4099854513718").

device(#{
    zigbee_model: ["DR_ZBD_NFC_P_45W_220-240V_1A2"],
    model: "4099854513718",
    vendor: "LEDVANCE",
    description: "PL CMFT 600 ZB P 33W 840 U19",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
