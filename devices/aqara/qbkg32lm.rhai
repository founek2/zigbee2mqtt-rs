// Aqara QBKG32LM — Smart wall switch H1 Pro (with neutral, triple rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.n3acn1").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.switch.n3acn1"],
    model: "QBKG32LM",
    vendor: "Aqara",
    description: "Smart wall switch H1 Pro (with neutral, triple rocker)",
    ota: true,
    endpoints: #{ left: 1, center: 2, right: 3 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("left"),
        e::switch_().with_endpoint("right"),
        e::switch_().with_endpoint("center"),
        e::power(),
        e::energy(),
        e::voltage(),
        e::device_temperature(),
        e::power_outage_memory(),
        e::led_disabled_night(),
        e::binary("flip_indicator_light", access::ALL, "ON", "OFF").with_description("After turn on, the indicator light turns on while switch is off, and vice versa").with_category("config"),
        e::enum_("operation_mode", access::ALL, ["control_relay", "decoupled"]).with_description("Decoupled mode for left button").with_endpoint("left"),
        e::enum_("operation_mode", access::ALL, ["control_relay", "decoupled"]).with_description("Decoupled mode for right button").with_endpoint("right"),
        e::enum_("operation_mode", access::ALL, ["control_relay", "decoupled"]).with_description("Decoupled mode for center button").with_endpoint("center"),
        e::power_outage_count(),
        e::action(["single_left", "double_left", "single_center", "double_center", "single_right", "double_right", "single_left_center", "double_left_center", "single_left_right", "double_left_right", "single_center_right", "double_center_right", "single_all", "double_all"]),
    ],

    from_zigbee: [fz::on_off(), lumi::fz_power(), lumi::fz_specific(), lumi::action_multistate()],
    to_zigbee: [tz::on_off(), lumi::tz_switch_operation_mode_opple(), lumi::tz_switch_power_outage_memory(), lumi::tz_led_disabled_night(), lumi::tz_flip_indicator_light()],

    extend: [lumi::zigbee_ota(), lumi::prevent_reset()],
});
