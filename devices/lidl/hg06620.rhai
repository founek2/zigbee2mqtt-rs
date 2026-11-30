// Lidl HG06620 — Silvercrest garden spike with 2 sockets
// Port of the zigbee-herdsman-converters definition (src/devices/lidl.ts, "HG06620").

device(#{
    fingerprint: [
        #{ model_id: "TS0101", manufacturer_name: "_TZ3000_br3laukf" },
    ],
    model: "HG06620",
    vendor: "Lidl",
    description: "Silvercrest garden spike with 2 sockets",
    ota: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ on_off_countdown: true, power_on_behavior: false }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
