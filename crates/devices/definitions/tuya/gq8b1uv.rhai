// Tuya gq8b1uv — Zigbee smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "gq8b1uv").

device(#{
    zigbee_model: ["gq8b1uv"],
    model: "gq8b1uv",
    vendor: "Tuya",
    description: "Zigbee smart dimmer",

    exposes: [
        e::light().with_brightness().set_access("state", access::STATE_SET).set_access("brightness", access::STATE_SET),
    ],

    from_zigbee: [tuya::fz_tuya_dimmer()],
    to_zigbee: [tuya::tz_tuya_dimmer_state(), tuya::tz_tuya_dimmer_level()],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
    ],
});
