// Aqara QBKG23LM — Smart wall switch D1 (with neutral, single rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.b1nacn02").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.switch.b1nacn02"],
    model: "QBKG23LM",
    vendor: "Aqara",
    description: "Smart wall switch D1 (with neutral, single rocker)",
    ota: true,
    device_type: "Router",
    endpoints: #{ system: 1 },

    exposes: [
        e::switch_(),
        e::power().with_access(access::STATE_GET),
        e::energy(),
        e::device_temperature(),
        e::voltage(),
        e::enum_("operation_mode", access::ALL, ["control_relay", "decoupled"]).with_description("Decoupled mode"),
        e::action(["single", "release"]),
    ],

    from_zigbee: [fz::on_off(), lumi::fz_power(), lumi::fz_basic(), lumi::action_multistate()],
    to_zigbee: [tz::on_off(), lumi::tz_power(), lumi::tz_switch_operation_mode_basic()],

    extend: [lumi::zigbee_ota(), lumi::prevent_reset(), force_power_source("Mains (single phase)")],
});
