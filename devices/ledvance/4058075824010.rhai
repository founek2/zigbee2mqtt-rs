// LEDVANCE 4058075824010 — LED Tube T8 EM Connected P 1500mm 24W 840
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075824010").

device(#{
    zigbee_model: ["TUBE_T8_CON_1500_24W_840ZBV"],
    model: "4058075824010",
    vendor: "LEDVANCE",
    description: "LED Tube T8 EM Connected P 1500mm 24W 840",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
        electricity_meter(),
    ],
});
