// Aqara QBKG12LM — Smart wall switch (with neutral, double rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.ctrl_ln2.aq1").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.ctrl_ln2.aq1", "lumi.ctrl_ln2"],
    model: "QBKG12LM",
    vendor: "Aqara",
    description: "Smart wall switch (with neutral, double rocker)",
    ota: true,
    endpoints: #{ left: 1, right: 2, system: 1 },
    multi_endpoint: true,
    multi_endpoint_skip: ["power", "energy"],

    exposes: [
        e::switch_().with_endpoint("left"),
        e::switch_().with_endpoint("right"),
        e::device_temperature(),
        e::energy(),
        e::power().with_access(access::STATE_GET),
        e::enum_("operation_mode", access::ALL, ["control_left_relay", "control_right_relay", "decoupled"]).with_description("Operation mode for left button").with_endpoint("left"),
        e::enum_("operation_mode", access::ALL, ["control_left_relay", "control_right_relay", "decoupled"]).with_description("Operation mode for right button").with_endpoint("right"),
        e::action(["single_left", "single_right", "single_both", "double_left", "double_right", "double_both", "hold_left", "hold_right", "hold_both", "release_left", "release_right", "release_both"]),
    ],

    from_zigbee: [lumi::fz_action(), lumi::action_multistate(), lumi::fz_on_off(), lumi::fz_basic(), lumi::fz_operation_mode_basic(), lumi::fz_power()],
    to_zigbee: [tz::on_off(), lumi::tz_switch_operation_mode_basic(), lumi::tz_power()],

    extend: [lumi::zigbee_ota(), lumi::prevent_reset(), force_power_source("Mains (single phase)")],
});
