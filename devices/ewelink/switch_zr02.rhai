// eWeLink SWITCH-ZR02 — Zigbee smart switch
// Port of the zigbee-herdsman-converters definition (src/devices/ewelink.ts, "SWITCH-ZR02").

device(#{
    zigbee_model: ["SWITCH-ZR02"],
    model: "SWITCH-ZR02",
    vendor: "eWeLink",
    description: "Zigbee smart switch",

    extend: [
        on_off(#{ power_on_behavior: false, skip_duplicate_transaction: true }),
        skip_default_response(),
    ],
});
