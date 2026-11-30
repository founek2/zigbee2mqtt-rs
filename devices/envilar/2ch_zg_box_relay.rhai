// Envilar 2CH-ZG-BOX-RELAY — 2 channel box relay
// Port of the zigbee-herdsman-converters definition (src/devices/envilar.ts, "2CH-ZG-BOX-RELAY").

device(#{
    zigbee_model: ["2CH-ZG-BOX-RELAY"],
    model: "2CH-ZG-BOX-RELAY",
    vendor: "Envilar",
    description: "2 channel box relay",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        on_off(#{ endpoint_names: ["l1", "l2"] }),
    ],
});
