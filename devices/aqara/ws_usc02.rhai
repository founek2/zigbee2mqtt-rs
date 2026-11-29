// Aqara WS-USC02 — Smart wall switch (no neutral, double rocker), US
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.b2laus01").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.switch.b2laus01"],
    model: "WS-USC02",
    vendor: "Aqara",
    description: "Smart wall switch (no neutral, double rocker), US",
    ota: true,
    endpoints: #{ top: 1, bottom: 2 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("top"),
        e::switch_().with_endpoint("bottom"),
        e::enum_("operation_mode", access::ALL, ["control_relay", "decoupled"]).with_description("Decoupled mode for top button").with_endpoint("top"),
        e::enum_("operation_mode", access::ALL, ["control_relay", "decoupled"]).with_description("Decoupled mode for bottom button").with_endpoint("bottom"),
        e::enum_("mode_switch", access::ALL, ["anti_flicker_mode", "quick_mode"]).with_description("Anti flicker mode can be used to solve blinking issues of some lights. Quick mode makes the device respond faster."),
        e::power_outage_count(),
        e::device_temperature(),
        e::binary("flip_indicator_light", access::ALL, "ON", "OFF").with_description("After turn on, the indicator light turns on while switch is off, and vice versa").with_category("config"),
        e::power_outage_memory(),
        e::action(["single_top", "single_bottom", "single_both", "double_top", "double_bottom", "double_both"]),
    ],

    from_zigbee: [fz::on_off(), lumi::action_multistate(), lumi::fz_specific()],
    to_zigbee: [tz::on_off(), lumi::tz_switch_operation_mode_opple(), lumi::tz_flip_indicator_light(), lumi::tz_switch_power_outage_memory(), lumi::tz_switch_mode_switch()],

    extend: [lumi::zigbee_ota(), lumi::prevent_reset()],

    configure: [
        zcl::write("manuSpecificLumi", 0x0009, "uint8", 1, #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE, disable_response: true }),
    ],
});
