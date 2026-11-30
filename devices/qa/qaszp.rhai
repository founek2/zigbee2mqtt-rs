// QA QASZP — Power sensor
// Port of the zigbee-herdsman-converters definition (src/devices/qa.ts, "QASZP").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3218_kwht8j5m" },
    ],
    model: "QASZP",
    vendor: "QA",
    description: "Power sensor",

    exposes: [
        e::voltage(),
        e::current(),
        e::power(),
        e::energy(),
        e::numeric("reactive_power_threshold", access::STATE_SET).with_unit("W").with_description("Reactive power threshold. Switch turns on when real power exceeds this value").with_value_min(3).with_value_max(30).with_value_step(0.1),
        e::numeric("max_effective_power", access::STATE_SET).with_unit("W").with_description("Maximum effective power supported").with_value_min(0).with_value_max(4800),
        e::enum_("status_report", access::STATE_SET, ["ON", "OFF"]).with_description("Enable threshold monitoring"),
        e::enum_("switch_status", access::STATE, ["ON", "OFF"]).with_description("Switch status"),
    ],

    from_zigbee: [fz::electrical_measurement(), fz::metering()],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [17, "energy", "divideBy1000"],
            [18, "current", "divideBy1000"],
            [19, "power", "divideBy10"],
            [20, "voltage", "divideBy10"],
            [101, "reactive_power_threshold", "divideBy10"],
            [102, "max_effective_power", "divideBy10"],
            [104, "status_report", "onOff"],
            [105, "switch_status", "onOff"],
        ], #{ send_command: "sendData" }),
        tuya::electricity_measurement_poll(),
    ],
});
