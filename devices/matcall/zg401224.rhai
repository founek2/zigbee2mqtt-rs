// Matcall ZG401224 — LED dimmer driver
// Port of the zigbee-herdsman-converters definition (src/devices/matcall_bv.ts, "ZG401224").

device(#{
    zigbee_model: ["ZG 401224"],
    model: "ZG401224",
    vendor: "Matcall",
    description: "LED dimmer driver",

    extend: [
        light(),
    ],
});
