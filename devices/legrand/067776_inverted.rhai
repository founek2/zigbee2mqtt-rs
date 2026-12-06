// Legrand 067776_inverted — Netatmo wired shutter switch
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "067776_inverted").

device(#{
    fingerprint: [
        #{ model_id: " Shutter switch with neutral\u0000\u0000\u0000", sw_build_id: "001a" },
        #{ model_id: " Shutter switch with neutral\u0000\u0000\u0000", sw_build_id: "00d\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u00000\u0012\u0002\u0000\t\u0007\u0000\u0018\u0002\u0003\u0008\u0000 \u00132\u0000\u0000\u0000\u0000X\u0002\n\u0000\u0000\u0000\u0000d\u0017\u0000\u0018\u0000" },
    ],
    model: "067776_inverted",
    vendor: "Legrand",
    description: "Netatmo wired shutter switch",
    ota: true,

    exposes: [
        e::cover().with_position(),
    ],

    from_zigbee: [fz::identify(), legrand::fz_binary_input_moving(), fz::cover_position_tilt(#{ cover_inverted: true }), legrand::fz_cluster_fc01()],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt(#{ cover_inverted: true }), legrand::tz_identify(), legrand::tz_led_mode()],

    extend: [
        legrand::devices_cluster(),
    ],

    configure: [
        zcl::bind("genBinaryInput", #{ endpoint: 1 }),
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::report("closuresWindowCovering", "currentPositionLiftPercentage", 1, 65000, 1, #{ endpoint: 1 }),
    ],
});
