// eWeLink ZB-SW01 — Smart light switch - 1 gang
// Port of the zigbee-herdsman-converters definition (src/devices/ewelink.ts, "ZB-SW01").

device(#{
    zigbee_model: ["ZB-SW01"],
    model: "ZB-SW01",
    vendor: "eWeLink",
    description: "Smart light switch - 1 gang",

    extend: [
        on_off(#{ power_on_behavior: false, skip_duplicate_transaction: true, configure_reporting: false }),
        skip_default_response(),
    ],
});
