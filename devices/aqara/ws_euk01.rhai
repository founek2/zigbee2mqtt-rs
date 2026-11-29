// Aqara WS-EUK01 — Smart wall switch H1 EU (no neutral, single rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.l1aeu1").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.switch.l1aeu1"],
    model: "WS-EUK01",
    vendor: "Aqara",
    description: "Smart wall switch H1 EU (no neutral, single rocker)",

    exposes: [
        e::switch_(),
        e::power_outage_memory(),
        e::binary("flip_indicator_light", access::ALL, "ON", "OFF").with_description("After turn on, the indicator light turns on while switch is off, and vice versa").with_category("config"),
        e::led_disabled_night(),
        e::power_outage_count(),
        e::device_temperature(),
        e::enum_("operation_mode", access::ALL, ["control_relay", "decoupled"]).with_description("Switches between direct relay control and action sending only").with_category("config"),
        e::enum_("mode_switch", access::ALL, ["anti_flicker_mode", "quick_mode"]).with_description("Features. Anti flicker mode can be used to solve blinking issues of some lights.Quick mode makes the device respond faster.").with_category("config"),
        e::action(["single", "double"]),
    ],

    from_zigbee: [fz::on_off(), lumi::action_multistate(), lumi::fz_specific()],
    to_zigbee: [tz::on_off(), lumi::tz_switch_operation_mode_opple(), lumi::tz_switch_power_outage_memory(), lumi::tz_flip_indicator_light(), lumi::tz_led_disabled_night(), lumi::tz_switch_mode_switch()],

    extend: [lumi::prevent_reset()],

    configure: [
        zcl::write("manuSpecificLumi", 0x0009, "uint8", 1, #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE, disable_response: true }),
    ],
});
