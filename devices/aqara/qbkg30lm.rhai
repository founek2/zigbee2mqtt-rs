// Aqara QBKG30LM — Smart wall switch H1 Pro (with neutral, single rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.n1acn1").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.switch.n1acn1"],
    model: "QBKG30LM",
    vendor: "Aqara",
    description: "Smart wall switch H1 Pro (with neutral, single rocker)",
    ota: true,

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
        e::voltage(),
        e::device_temperature(),
        e::power_outage_memory(),
        e::led_disabled_night(),
        e::binary("flip_indicator_light", access::ALL, "ON", "OFF").with_description("After turn on, the indicator light turns on while switch is off, and vice versa").with_category("config"),
        e::enum_("operation_mode", access::ALL, ["control_relay", "decoupled"]).with_description("Decoupled mode"),
        e::power_outage_count(),
        e::action(["single", "double"]),
    ],

    from_zigbee: [fz::on_off(), lumi::fz_power(), lumi::fz_specific(), lumi::action_multistate()],
    to_zigbee: [tz::on_off(), lumi::tz_switch_operation_mode_opple(), lumi::tz_switch_power_outage_memory(), lumi::tz_led_disabled_night(), lumi::tz_flip_indicator_light()],

    extend: [lumi::zigbee_ota(), lumi::prevent_reset()],
});
