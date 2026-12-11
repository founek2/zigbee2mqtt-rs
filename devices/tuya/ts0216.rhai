// Tuya TS0216 — Sound and flash siren
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0216").

device(#{
    zigbee_model: ["TS0216"],
    model: "TS0216",
    vendor: "Tuya",
    description: "Sound and flash siren",
    white_label: [
        #{ vendor: "Hejhome", model: "GKZ-SA141", description: "Sound and flash siren", fingerprint: [#{ manufacturer_name: "_TYZB01_sbpc1zrb" }] },
    ],
    device_type: "EndDevice",

    exposes: [
        e::battery(),
        e::binary("alarm", access::STATE_SET, true, false),
        e::numeric("volume", access::ALL).with_description("Volume of siren").with_value_min(0).with_value_max(100),
    ],

    from_zigbee: [tuya::fz_ts0216_siren(), fz::battery()],
    to_zigbee: [tuya::tz_ts0216_alarm(), tuya::tz_ts0216_duration(), tuya::tz_ts0216_volume()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
    ],
});
