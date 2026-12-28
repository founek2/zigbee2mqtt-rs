// MoveSmart MS-JT-63 — Din rail switch with power monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/movesmart.ts, "MS-JT-63").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_lnsk1ead" },
    ],
    model: "MS-JT-63",
    vendor: "MoveSmart",
    description: "Din rail switch with power monitoring",

    exposes: [
        tuya::exposes::switch_(),
        e::power(),
        e::current(),
        e::voltage(),
        e::energy().with_description("Consumed energy"),
        e::enum_("power_outage_memory", access::STATE_SET, ["on", "off", "restore"]).with_description("Recover state after power outage"),
        e::enum_("fault", access::STATE, ["clear", "short_circuit_alarm", "surge_alarm", "overload_alarm", "leakagecurr_alarm", "temp_dif_fault", "fire_alarm", "high_power_alarm", "self_test_alarm", "ov_cr", "unbalance_alarm", "ov_vol", "undervoltage_alarm", "miss_phase_alarm", "outage_alarm", "magnetism_alarm", "credit_alarm", "no_balance_alarm"]).with_description("Fault status of the device"),
        e::text("meter_id", access::STATE).with_description("Meter ID"),
        e::numeric("recover_cnt", access::STATE_SET).with_description("Reclosing attempt limit").with_value_min(1).with_value_max(99),
        e::binary("recover_enable", access::STATE_SET, "ON", "OFF").with_description("Reclosing enable"),
        e::numeric("leak_delay", access::STATE_SET).with_description("Reclosing recovery time").with_value_min(1).with_value_max(99),
        e::enum_("status", access::STATE, ["0", "1", "2"]).with_description("Device status"),
        e::enum_("relay_power_on_state", access::STATE_SET, ["Off", "On", "Restore"]).with_description("Relay power-on state setting"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "energy", "divideBy100"],
            [3, (), ()],
            [4, (), ()],
            [6, (), "phaseVariant3"],
            [10, "fault", #{ lookup: #{ "clear": 0, "ov_cr": 1, "unbalance_alarm": 2, "ov_vol": 4, "undervoltage_alarm": 8, "miss_phase_alarm": 16, "outage_alarm": 32, "magnetism_alarm": 64, "terminal_alarm": 128, "cover_alarm": 256, "credit_alarm": 512, "no_balance_alarm": 1024, "battery_alarm": 2048, "meter_hardware_alarm": 4096 } }],
            [16, "state", "onOff"],
            [18, "meter_id", #{ from: |v, meta| if type_of(v) == "array" { buffer::from([v[0], v[1], v[2], v[3]]).read_uint32_be(0) } else { v } }],
            [23, "power_outage_memory", #{ lookup: #{ "on": 0, "off": 1, "restore": 2 } }],
            [102, "recover_cnt", "raw"],
            [104, "recover_enable", "onOff"],
            [107, "leak_delay", "raw"],
            [127, "status", #{ lookup: #{ "0": tuya::enum_(0), "1": tuya::enum_(1), "2": tuya::enum_(2) } }],
            [134, "relay_power_on_state", #{ lookup: #{ "Off": 0, "On": 1, "Restore": 2 } }],
        ]),
    ],
});
