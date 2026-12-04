// Cleverio SS300 — Temperature/humdity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/cleverio.ts, "SS300").

device(#{
    fingerprint: [
        #{ model_id: "SM0201", manufacturer_name: "_TYZB01_lzrhtcxu" },
    ],
    model: "SS300",
    vendor: "Cleverio",
    description: "Temperature/humdity sensor",

    exposes: [
        e::battery().with_access(access::STATE_GET),
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [fz::temperature(), fz::humidity(), fz::battery()],
    to_zigbee: [tz::battery_percentage_remaining()],
});
