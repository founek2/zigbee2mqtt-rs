// Tuya QS-Zigbee-SEC01-U — Zigbee 3.0 smart light switch module 1 gang
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "QS-Zigbee-SEC01-U").

device(#{
    fingerprint: [
        #{ model_id: "TS000F", manufacturer_name: "_TZ3000_hdc8bbha" },
    ],
    model: "QS-Zigbee-SEC01-U",
    vendor: "Tuya",
    description: "Zigbee 3.0 smart light switch module 1 gang",
    version: "0.0.1",
    device_type: "EndDevice",

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
