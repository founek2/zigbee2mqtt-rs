// Aqara WS-USC03 — Smart wall switch (with neutral, single rocker), US
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.b1naus01").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.switch.b1naus01"],
    model: "WS-USC03",
    vendor: "Aqara",
    description: "Smart wall switch (with neutral, single rocker), US",
    ota: true,

    exposes: [
        e::switch_(),
        e::binary("flip_indicator_light", access::ALL, "ON", "OFF").with_description("After turn on, the indicator light turns on while switch is off, and vice versa").with_category("config"),
        e::power_outage_count(),
        e::device_temperature(),
        e::power().with_access(access::STATE_GET),
        e::energy(),
        e::voltage(),
        e::power_outage_memory(),
        e::enum_("operation_mode", access::ALL, ["control_relay", "decoupled"]).with_description("Decoupled mode"),
        e::action(["single", "double"]),
    ],

    from_zigbee: [fz::on_off(), lumi::fz_power(), lumi::action_multistate(), lumi::fz_specific()],
    to_zigbee: [tz::on_off(), lumi::tz_power(), lumi::tz_switch_operation_mode_opple(), lumi::tz_switch_power_outage_memory(), lumi::tz_flip_indicator_light()],

    extend: [lumi::zigbee_ota(), lumi::prevent_reset()],

    configure: [
        zcl::write("manuSpecificLumi", 0x0009, "uint8", 1, #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE, disable_response: true }),
    ],
});
