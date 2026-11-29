// Aqara WS-EUK04 — Smart wall switch H1 EU (with neutral, double rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.n2aeu1").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.switch.n2aeu1"],
    model: "WS-EUK04",
    vendor: "Aqara",
    description: "Smart wall switch H1 EU (with neutral, double rocker)",
    ota: true,
    endpoints: #{ left: 1, right: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["power", "energy"],

    exposes: [
        e::switch_().with_endpoint("left"),
        e::switch_().with_endpoint("right"),
        e::power().with_access(access::STATE_GET),
        e::energy(),
        e::enum_("operation_mode", access::ALL, ["control_relay", "decoupled"]).with_description("Decoupled mode for left button").with_endpoint("left"),
        e::enum_("operation_mode", access::ALL, ["control_relay", "decoupled"]).with_description("Decoupled mode for right button").with_endpoint("right"),
        e::device_temperature(),
        e::power_outage_memory(),
        e::binary("flip_indicator_light", access::ALL, "ON", "OFF").with_description("After turn on, the indicator light turns on while switch is off, and vice versa").with_category("config"),
        e::led_disabled_night(),
        e::power_outage_count(),
        e::action(["single_left", "double_left", "single_right", "double_right", "single_both", "double_both"]),
    ],

    from_zigbee: [fz::on_off(), lumi::fz_power(), lumi::action_multistate(), lumi::fz_specific()],
    to_zigbee: [tz::on_off(), lumi::tz_power(), lumi::tz_switch_operation_mode_opple(), lumi::tz_switch_power_outage_memory(), lumi::tz_flip_indicator_light(), lumi::tz_led_disabled_night()],

    extend: [lumi::zigbee_ota(), lumi::prevent_reset()],

    configure: [
        zcl::write("manuSpecificLumi", 0x0009, "uint8", 1, #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE, disable_response: true }),
    ],
});
