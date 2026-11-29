// Aqara ZNCZ15LM — Smart plug T1, CN
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.plug.macn01").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.plug.macn01"],
    model: "ZNCZ15LM",
    vendor: "Aqara",
    description: "Smart plug T1, CN",
    ota: true,

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
        e::device_temperature(),
        e::voltage(),
        e::current(),
        e::consumer_connected(),
        e::power_outage_memory(),
        e::led_disabled_night(),
        e::button_lock(),
        e::numeric("overload_protection", access::ALL).with_unit("W").with_description("Maximum allowed load, turns off if exceeded").with_category("config").with_value_min(100).with_value_max(2500),
    ],

    from_zigbee: [fz::on_off(), lumi::fz_power(), lumi::fz_specific()],
    to_zigbee: [tz::on_off(), lumi::tz_switch_power_outage_memory(), lumi::tz_led_disabled_night(), lumi::tz_overload_protection(), lumi::tz_socket_button_lock()],

    extend: [lumi::zigbee_ota()],
});
