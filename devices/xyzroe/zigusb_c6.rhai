// xyzroe ZigUSB_C6 — Zigbee USB switch with monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/xyzroe.ts, "ZigUSB_C6").

device(#{
    zigbee_model: ["ZigUSB_C6"],
    model: "ZigUSB_C6",
    vendor: "xyzroe",
    description: "Zigbee USB switch with monitoring",
    ota: true,
    multi_endpoint: true,

    exposes: [
        e::numeric("restart", access::SET).with_unit("seconds").with_description("Restart USB device - OFF time").with_value_min(1).with_value_max(30).with_value_step(1).with_endpoint("4"),
    ],
    to_zigbee: [#{ key: ["restart", "interval"], convert_set: |key, value, meta| { assert_number(value, key); let state = #{}; state[key] = value; let action = if key == "restart" { zcl::command("genOnOff", "onWithTimedOff", #{ ctrlbits: 0, ontime: math_round(value * 10), offwaittime: 0 }) } else { zcl::report("genOnOff", "onOff", value, value, 0) }; #{ actions: [action], state: state } } }],

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4]] }),
        identify(),
        electricity_meter(#{ cluster: "electrical", electrical_measurement_type: "both", current: #{ change: 100 }, power: #{ change: 100 }, voltage: #{ change: 100 }, endpoint_names: ["1"] }),
        temperature(),
        on_off(#{ endpoint_names: ["1"], description: "Controls the USB port" }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["2"], description: "LED indicates the Zigbee status" }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["3"], description: "LED indicates the USB state" }),
        ias_zone_alarm(#{ zone_type: "generic", zone_attributes: ["alarm_1"], description: "Over current alarm" }),
    ],
});
