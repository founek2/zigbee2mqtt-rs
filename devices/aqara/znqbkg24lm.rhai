// Aqara ZNQBKG24LM — Smart wall switch H1M (with neutral, single rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.acn029").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.switch.acn029"],
    model: "ZNQBKG24LM",
    vendor: "Aqara",
    description: "Smart wall switch H1M (with neutral, single rocker)",
    ota: true,

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
        e::voltage(),
        e::device_temperature(),
        e::enum_("operation_mode", access::ALL, ["control_relay", "decoupled"]).with_description("Decoupled mode"),
        e::power_outage_memory(),
        e::led_disabled_night(),
        e::binary("flip_indicator_light", access::ALL, "ON", "OFF").with_description("After turn on, the indicator light turns on while switch is off, and vice versa").with_category("config"),
        e::action(["single", "double"]),
    ],

    from_zigbee: [fz::on_off(), lumi::fz_power(), lumi::action_multistate(), lumi::fz_specific()],
    to_zigbee: [tz::on_off(), lumi::tz_switch_operation_mode_opple(), lumi::tz_switch_power_outage_memory(), lumi::tz_led_disabled_night(), lumi::tz_flip_indicator_light()],

    extend: [lumi::zigbee_ota(), lumi::prevent_reset()],
});
