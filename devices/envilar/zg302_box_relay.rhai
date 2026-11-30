// Envilar ZG302-BOX-RELAY — Zigbee AC in wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/envilar.ts, "ZG302-BOX-RELAY").

device(#{
    zigbee_model: ["ZG302-BOX-RELAY"],
    model: "ZG302-BOX-RELAY",
    vendor: "Envilar",
    description: "Zigbee AC in wall switch",

    extend: [
        on_off(),
    ],
});
