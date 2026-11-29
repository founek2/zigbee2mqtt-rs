// Aqara QBKG04LM — Smart wall switch (no neutral, single rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.ctrl_neutral1").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.ctrl_neutral1"],
    model: "QBKG04LM",
    vendor: "Aqara",
    description: "Smart wall switch (no neutral, single rocker)",
    ota: true,
    device_type: "EndDevice",
    endpoints: #{ system: 1, "default": 2 },

    exposes: [
        e::switch_(),
        e::enum_("operation_mode", access::STATE_SET, ["control_relay", "decoupled"]).with_description("Decoupled mode"),
        e::action(["release", "hold", "double", "single", "hold_release"]),
    ],

    from_zigbee: [lumi::fz_on_off(), lumi::fz_action(), lumi::fz_operation_mode_basic()],
    to_zigbee: [tz::on_off(), lumi::tz_switch_operation_mode_basic(#{ get: false })],

    extend: [lumi::zigbee_ota(), lumi::prevent_reset()],
});
