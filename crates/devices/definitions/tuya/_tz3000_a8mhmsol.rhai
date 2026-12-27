// Tuya _TZ3000_a8mhmsol — 2 gang switch module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "_TZ3000_a8mhmsol").

device(#{
    fingerprint: [
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_a8mhmsol" },
    ],
    model: "_TZ3000_a8mhmsol",
    vendor: "Tuya",
    description: "2 gang switch module",
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["power_on_behavior"],

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true, backlight_mode_off_on: true, indicator_mode: true, on_off_countdown: true, inching_switch: true, endpoints: ["l1", "l2"] }),
        tuya::common_private_cluster(),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
    ],
});
