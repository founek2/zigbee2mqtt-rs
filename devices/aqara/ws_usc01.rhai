// Aqara WS-USC01 — Smart wall switch (no neutral, single rocker), US
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.b1laus01").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.switch.b1laus01"],
    model: "WS-USC01",
    vendor: "Aqara",
    description: "Smart wall switch (no neutral, single rocker), US",
    ota: true,

    exposes: [
        e::switch_(),
        e::binary("flip_indicator_light", access::ALL, "ON", "OFF").with_description("After turn on, the indicator light turns on while switch is off, and vice versa").with_category("config"),
        e::power_outage_memory(),
        e::enum_("operation_mode", access::ALL, ["control_relay", "decoupled"]).with_description("Decoupled mode"),
        e::enum_("mode_switch", access::ALL, ["anti_flicker_mode", "quick_mode"]).with_description("Anti flicker mode can be used to solve blinking issues of some lights. Quick mode makes the device respond faster."),
        e::power_outage_count(),
        e::device_temperature(),
        e::action(["single", "double"]),
    ],

    from_zigbee: [fz::on_off(), lumi::action_multistate(), lumi::fz_specific()],
    to_zigbee: [tz::on_off(), lumi::tz_switch_operation_mode_opple(), lumi::tz_flip_indicator_light(), lumi::tz_switch_mode_switch(), lumi::tz_switch_power_outage_memory()],

    extend: [lumi::zigbee_ota(), lumi::prevent_reset(), force_power_source("Mains (single phase)")],

    configure: [
        zcl::write("manuSpecificLumi", 0x0009, "uint8", 1, #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE, disable_response: true }),
    ],
});
