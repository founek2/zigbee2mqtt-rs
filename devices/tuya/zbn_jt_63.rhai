// Tuya ZBN-JT-63 — Din rail switch with power monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZBN-JT-63").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_jcwbwckh" },
    ],
    model: "ZBN-JT-63",
    vendor: "Tuya",
    description: "Din rail switch with power monitoring",

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::power(),
        e::current(),
        e::voltage(),
        e::energy().with_description("Consumed energy"),
        e::enum_("power_outage_memory", access::STATE_SET, ["on", "off", "restore"]).with_description("Recover state after power outage"),
        e::enum_("fault", access::STATE, ["clear", "short_circuit_alarm", "surge_alarm", "overload_alarm", "leakagecurr_alarm", "temp_dif_fault", "fire_alarm", "high_power_alarm", "self_test_alarm", "ov_cr", "unbalance_alarm", "ov_vol", "undervoltage_alarm", "miss_phase_alarm", "outage_alarm", "magnetism_alarm", "credit_alarm", "no_balance_alarm"]).with_description("Fault status of the device (clear = nothing)"),
        e::text("meter_id", access::STATE).with_description("Meter ID (ID of device)"),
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
            [18, "meter_id", #{ from: |v, meta| if type_of(v) == "array" { buffer::from([v.byte(0), v.byte(1), v.byte(2), v.byte(3)]).read_uint32_be(0) } else { v } }],
            [23, "power_outage_memory", #{ lookup: #{ "on": 0, "off": 1, "restore": 2 } }],
        ]),
    ],
});
