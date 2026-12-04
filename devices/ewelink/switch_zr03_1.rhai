// eWeLink SWITCH-ZR03-1 — Zigbee smart switch
// Port of the zigbee-herdsman-converters definition (src/devices/ewelink.ts, "SWITCH-ZR03-1").

device(#{
    zigbee_model: ["SWITCH-ZR03-1"],
    model: "SWITCH-ZR03-1",
    vendor: "eWeLink",
    description: "Zigbee smart switch",

    extend: [
        on_off(#{ skip_duplicate_transaction: true }),
        skip_default_response(),
    ],
});
