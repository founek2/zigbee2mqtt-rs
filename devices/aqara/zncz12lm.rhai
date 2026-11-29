// Aqara ZNCZ12LM — Smart plug US
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.plug.maus01").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.plug.maus01"],
    model: "ZNCZ12LM",
    vendor: "Aqara",
    description: "Smart plug US",
    ota: true,

    exposes: [
        e::switch_(),
        e::power().with_access(access::STATE_GET),
        e::energy(),
        e::device_temperature(),
        e::voltage(),
        e::current(),
        e::consumer_connected(),
        e::led_disabled_night(),
        e::power_outage_memory(),
        e::binary("auto_off", access::ALL, true, false).with_label("Auto OFF").with_description("Turn the device automatically off when attached device consumes less than 2W for 20 minutes").with_category("config"),
        e::numeric("overload_protection", access::ALL).with_unit("W").with_description("Maximum allowed load, turns off if exceeded").with_category("config").with_value_min(100).with_value_max(2300),
    ],

    from_zigbee: [fz::on_off(), lumi::fz_power(), lumi::fz_specific(), lumi::fz_basic()],
    to_zigbee: [tz::on_off(), lumi::tz_power(), lumi::tz_switch_power_outage_memory(), lumi::tz_auto_off(), lumi::tz_led_disabled_night(), lumi::tz_overload_protection()],

    extend: [lumi::zigbee_ota()],
});
