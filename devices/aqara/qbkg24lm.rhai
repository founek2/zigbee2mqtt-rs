// Aqara QBKG24LM — Smart wall switch D1 (with neutral, double rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.b2nacn02").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.switch.b2nacn02"],
    model: "QBKG24LM",
    vendor: "Aqara",
    description: "Smart wall switch D1 (with neutral, double rocker)",
    ota: true,
    endpoints: #{ left: 1, right: 2, system: 1 },
    multi_endpoint: true,
    multi_endpoint_skip: ["power", "energy"],

    exposes: [
        e::switch_().with_endpoint("left"),
        e::switch_().with_endpoint("right"),
        e::energy(),
        e::power().with_access(access::STATE_GET),
        e::enum_("operation_mode", access::ALL, ["control_left_relay", "decoupled"]).with_description("Decoupled mode for left button").with_endpoint("left"),
        e::enum_("operation_mode", access::ALL, ["control_right_relay", "decoupled"]).with_description("Decoupled mode for right button").with_endpoint("right"),
        e::action(["hold_left", "single_left", "double_left", "single_right", "double_right", "single_both", "double_both"]),
    ],

    from_zigbee: [fz::on_off(), lumi::fz_power(), lumi::action_multistate(), lumi::fz_operation_mode_basic(), lumi::fz_specific(), lumi::fz_basic()],
    to_zigbee: [tz::on_off(), lumi::tz_power(), lumi::tz_switch_operation_mode_basic()],

    extend: [lumi::zigbee_ota(), lumi::prevent_reset()],
});
