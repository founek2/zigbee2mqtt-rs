// Tuya QS-Zigbee-SEC01-DC — Mini 1 Gang Zigbee Switch Module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "QS-Zigbee-SEC01-DC").

device(#{
    fingerprint: [
        #{ model_id: "TS000F", manufacturer_name: "_TZ3218_hdc8bbha" },
    ],
    model: "QS-Zigbee-SEC01-DC",
    vendor: "Tuya",
    description: "Mini 1 Gang Zigbee Switch Module",
    device_type: "EndDevice",

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_outage_memory: true }),
        enum_lookup(#{ name: "switch_type", lookup: [["momentary", 0], ["toggle", 1], ["state", 2]], cluster: "genOnOff", attribute: #{ id: 32769, type: 48 }, description: "External switch type", manufacturer_code: 4417 }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
