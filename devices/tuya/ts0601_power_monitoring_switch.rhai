// Tuya TS0601_power_monitoring_switch — Touch panel switch with power monitoring and timer
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_power_monitoring_switch").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_apiu8k13" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_q9qytwfa" },
    ],
    model: "TS0601_power_monitoring_switch",
    vendor: "Tuya",
    description: "Touch panel switch with power monitoring and timer",

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::numeric("countdown", access::STATE_SET).with_unit("m").with_description("Countdown to turn off").with_value_min(0).with_value_max(120),
        e::energy(),
        e::current(),
        e::power(),
        e::voltage(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [7, "countdown", "countdown"],
            [20, "energy", "divideBy100"],
            [21, "current", "divideBy1000"],
            [22, "power", "raw"],
            [23, "voltage", "raw"],
        ]),
    ],
});
