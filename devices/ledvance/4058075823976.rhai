// LEDVANCE 4058075823976 — LED Tube T8 EM Connected 1200 mm 16W 840
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075823976").

device(#{
    zigbee_model: ["TUBE_T8_CON_1200_16W_840ZBV"],
    model: "4058075823976",
    vendor: "LEDVANCE",
    description: "LED Tube T8 EM Connected 1200 mm 16W 840",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
        identify(),
    ],
});
