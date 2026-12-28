// EARU EAYCBM-Z-1P — Smart circuit breaker with energy metering
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "EAYCBM-Z-1P").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_davzgqq0" },
    ],
    model: "EAYCBM-Z-1P",
    vendor: "EARU",
    description: "Smart circuit breaker with energy metering",
    white_label: [
        #{ vendor: "EARU", model: "EAYCBM-Z-2P", description: "Smart circuit breaker with energy metering and RCD" },
    ],

    exposes: [
        tuya::exposes::switch_(),
        e::energy(),
        e::power(),
        e::voltage(),
        e::current(),
        e::binary("over_current_breaker", access::STATE_SET, "ON", "OFF").with_description("Switch off when current exceeds the threshold"),
        e::numeric("over_current_threshold", access::STATE_SET).with_unit("A").with_description("Overcurrent threshold").with_value_min(1).with_value_max(63).with_value_step(1),
        e::binary("over_voltage_breaker", access::STATE_SET, "ON", "OFF").with_description("Switch off when voltage exceeds the threshold"),
        e::numeric("over_voltage_threshold", access::STATE_SET).with_unit("V").with_description("Overvoltage threshold").with_value_min(230).with_value_max(300).with_value_step(1),
        e::binary("under_voltage_breaker", access::STATE_SET, "ON", "OFF").with_description("Switch off when voltage drops below the threshold"),
        e::numeric("under_voltage_threshold", access::STATE_SET).with_unit("V").with_description("Undervoltage threshold").with_value_min(80).with_value_max(220).with_value_step(1),
        e::binary("leakage_breaker", access::STATE, "ON", "OFF").with_description("Residual current protection enabled (EAYCBM-Z-2P with RCD only)"),
        e::numeric("leakage_threshold", access::STATE).with_unit("mA").with_description("Residual current trip threshold (EAYCBM-Z-2P with RCD only)"),
        e::text("breaker_id", access::STATE).with_description("Breaker identifier"),
    ],

    extend: [
        tuya::base(#{ query_on_configure: true, query_on_device_announce: true }),
        tuya::datapoints([
            [1, "energy", "divideBy100"],
            [6, (), "phaseVariant2"],
            [16, "state", "onOff"],
            [17, (), #{ threshold_blocks: [[4, "leakage"]] }],
            [18, (), #{ threshold_blocks: [[1, "over_current"], [3, "over_voltage"], [4, "under_voltage"]] }],
            [18, "over_current_breaker", #{ threshold_blocks: [[1, "over_current"], [3, "over_voltage"], [4, "under_voltage"]] }],
            [18, "over_current_threshold", #{ threshold_blocks: [[1, "over_current"], [3, "over_voltage"], [4, "under_voltage"]] }],
            [18, "over_voltage_breaker", #{ threshold_blocks: [[1, "over_current"], [3, "over_voltage"], [4, "under_voltage"]] }],
            [18, "over_voltage_threshold", #{ threshold_blocks: [[1, "over_current"], [3, "over_voltage"], [4, "under_voltage"]] }],
            [18, "under_voltage_breaker", #{ threshold_blocks: [[1, "over_current"], [3, "over_voltage"], [4, "under_voltage"]] }],
            [18, "under_voltage_threshold", #{ threshold_blocks: [[1, "over_current"], [3, "over_voltage"], [4, "under_voltage"]] }],
            [19, "breaker_id", "raw"],
        ]),
    ],
});
