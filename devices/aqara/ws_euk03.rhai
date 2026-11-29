// Aqara WS-EUK03 — Smart wall switch H1 EU (with neutral, single rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.n1aeu1").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.switch.n1aeu1"],
    model: "WS-EUK03",
    vendor: "Aqara",
    description: "Smart wall switch H1 EU (with neutral, single rocker)",
    ota: true,

    exposes: [
        e::switch_(),
        e::power().with_access(access::STATE_GET),
        e::energy(),
        e::binary("flip_indicator_light", access::ALL, "ON", "OFF").with_description("After turn on, the indicator light turns on while switch is off, and vice versa").with_category("config"),
        e::power_outage_memory(),
        e::device_temperature(),
        e::led_disabled_night(),
        e::power_outage_count(),
        e::enum_("operation_mode", access::ALL, ["control_relay", "decoupled"]).with_description("Decoupled mode"),
        e::action(["single", "double"]),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement(), lumi::action_multistate(), lumi::fz_specific()],
    to_zigbee: [tz::on_off(), tz::electrical_measurement_power(), lumi::tz_switch_operation_mode_opple(), lumi::tz_switch_power_outage_memory(), lumi::tz_flip_indicator_light(), lumi::tz_led_disabled_night()],

    extend: [lumi::zigbee_ota(), lumi::prevent_reset()],

    configure: [
        zcl::write("manuSpecificLumi", 0x0009, "uint8", 1, #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE, disable_response: true }),
    ],
});
