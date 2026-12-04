// eWeLink SA-030-1 — Zigbee 3.0 smart plug 13A (3120W)(UK version)
// Port of the zigbee-herdsman-converters definition (src/devices/ewelink.ts, "SA-030-1").

device(#{
    zigbee_model: ["SA-030-1"],
    model: "SA-030-1",
    vendor: "eWeLink",
    description: "Zigbee 3.0 smart plug 13A (3120W)(UK version)",

    extend: [
        on_off(#{ skip_duplicate_transaction: true }),
        skip_default_response(),
    ],
});
