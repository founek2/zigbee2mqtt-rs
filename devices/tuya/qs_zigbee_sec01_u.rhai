// Tuya QS-Zigbee-SEC01-U — Zigbee 3.0 smart light switch module 1 gang
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "QS-Zigbee-SEC01-U").

device(#{
    fingerprint: [
        #{ model_id: "TS000F", manufacturer_name: "_TZ3000_hdc8bbha" },
    ],
    model: "QS-Zigbee-SEC01-U",
    vendor: "Tuya",
    description: "Zigbee 3.0 smart light switch module 1 gang",
    device_type: "EndDevice",

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
