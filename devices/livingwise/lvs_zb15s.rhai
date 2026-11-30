// LivingWise LVS-ZB15S — Zigbee smart in-wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/livingwise.ts, "LVS-ZB15S").

device(#{
    zigbee_model: ["545df2981b704114945f6df1c780515a"],
    model: "LVS-ZB15S",
    vendor: "LivingWise",
    description: "Zigbee smart in-wall switch",

    extend: [
        on_off(),
    ],
});
