// Aqara QBKG11LM — Smart wall switch (with neutral, single rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.ctrl_ln1.aq1").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.ctrl_ln1.aq1", "lumi.ctrl_ln1"],
    model: "QBKG11LM",
    vendor: "Aqara",
    description: "Smart wall switch (with neutral, single rocker)",
    ota: true,
    endpoints: #{ system: 1 },

    exposes: [
        e::switch_(),
        e::power().with_access(access::STATE_GET),
        e::device_temperature(),
        e::energy(),
        e::enum_("operation_mode", access::ALL, ["control_relay", "decoupled"]).with_description("Decoupled mode"),
        e::power_outage_memory().with_access(access::STATE_SET),
        e::action(["single", "double", "release", "hold"]),
    ],

    from_zigbee: [lumi::fz_action(), lumi::action_multistate(), lumi::fz_on_off(), lumi::fz_basic(), lumi::fz_operation_mode_basic(), lumi::fz_power()],
    to_zigbee: [tz::on_off(), lumi::tz_switch_operation_mode_basic(), lumi::tz_power(), lumi::tz_switch_power_outage_memory()],

    extend: [lumi::zigbee_ota(), lumi::prevent_reset(), force_power_source("Mains (single phase)")],
});
