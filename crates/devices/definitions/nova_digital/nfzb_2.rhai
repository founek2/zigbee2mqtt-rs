// Nova Digital NFZB-2 — 2-Gang switch with backlight, countdown and inching
// Port of the zigbee-herdsman-converters definition (src/devices/nova_digital.ts, "NFZB-2").

device(#{
    fingerprint: [
        #{ model_id: "TS0002", manufacturer_name: "_TZ3210_5ksufhqi" },
    ],
    model: "NFZB-2",
    vendor: "Nova Digital",
    description: "2-Gang switch with backlight, countdown and inching",
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_outage_memory: true, backlight_mode_off_on: true, indicator_mode: true, on_off_countdown: true, inching_switch: true, endpoints: ["l1", "l2"] }),
        tuya::common_private_cluster(),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
    ],
});
