// Lupus LS12136 — 2 gang outdoor mains socket (without power meter)
// Port of the zigbee-herdsman-converters definition (src/devices/lupus.ts, "LS12136").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_9dm33lp8" },
    ],
    model: "LS12136",
    vendor: "Lupus",
    description: "2 gang outdoor mains socket (without power meter)",
    ota: true,
    endpoints: #{ left: 1, right: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["power", "current", "voltage", "energy"],

    extend: [
        tuya::base(),
        tuya::on_off(#{ electrical_measurements: false, power_outage_memory: true, indicator_mode: true, child_lock: true, endpoints: ["left", "right"] }),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
