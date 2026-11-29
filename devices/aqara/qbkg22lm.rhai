// Aqara QBKG22LM — Smart wall switch D1 (no neutral, double rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.b2lacn02").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.switch.b2lacn02"],
    model: "QBKG22LM",
    vendor: "Aqara",
    description: "Smart wall switch D1 (no neutral, double rocker)",
    device_type: "EndDevice",
    endpoints: #{ system: 1, left: 2, right: 3 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("left"),
        e::switch_().with_endpoint("right"),
        e::enum_("operation_mode", access::ALL, ["control_left_relay", "control_right_relay", "decoupled"]).with_description("Operation mode for left button").with_endpoint("left"),
        e::enum_("operation_mode", access::ALL, ["control_left_relay", "control_right_relay", "decoupled"]).with_description("Operation mode for right button").with_endpoint("right"),
        e::action(["release_left", "release_right", "release_both", "double_left", "double_right", "single_left", "single_right", "hold_release_left"]),
    ],

    from_zigbee: [lumi::fz_on_off(), lumi::fz_action(), lumi::fz_operation_mode_basic()],
    to_zigbee: [tz::on_off(), lumi::tz_switch_operation_mode_basic()],

    extend: [lumi::prevent_reset()],
});
