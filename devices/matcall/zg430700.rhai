// Matcall ZG430700 — LED dimmer driver
// Port of the zigbee-herdsman-converters definition (src/devices/matcall_bv.ts, "ZG430700").

device(#{
    zigbee_model: ["ZG 430700", "ZG  430700"],
    model: "ZG430700",
    vendor: "Matcall",
    description: "LED dimmer driver",

    extend: [
        light(),
    ],
});
