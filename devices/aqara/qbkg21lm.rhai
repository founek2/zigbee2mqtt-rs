// Aqara QBKG21LM — Smart wall switch D1 (no neutral, single rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.b1lacn02").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.switch.b1lacn02"],
    model: "QBKG21LM",
    vendor: "Aqara",
    description: "Smart wall switch D1 (no neutral, single rocker)",
    device_type: "EndDevice",
    endpoints: #{ system: 1, "default": 2 },

    exposes: [
        e::switch_(),
        e::enum_("operation_mode", access::ALL, ["control_relay", "decoupled"]).with_description("Decoupled mode"),
        e::action(["release", "hold", "double", "single", "hold_release"]),
    ],

    from_zigbee: [lumi::fz_on_off(), lumi::fz_action(), lumi::fz_operation_mode_basic()],
    to_zigbee: [tz::on_off(), lumi::tz_switch_operation_mode_basic()],

    extend: [lumi::prevent_reset(), force_power_source("Mains (single phase)")],
});
