// Aqara QBCZ15LM — Smart wall outlet H1 (USB)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.plug.sacn03").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.plug.sacn03"],
    model: "QBCZ15LM",
    vendor: "Aqara",
    description: "Smart wall outlet H1 (USB)",
    ota: true,
    endpoints: #{ relay: 1, usb: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["power", "energy"],

    exposes: [
        e::switch_().with_endpoint("relay"),
        e::switch_().with_endpoint("usb"),
        e::power(),
        e::energy(),
        e::device_temperature(),
        e::voltage(),
        e::current(),
        e::power_outage_memory(),
        e::led_disabled_night(),
        e::button_lock(),
        e::enum_("button_switch_mode", access::ALL, ["relay", "relay_and_usb"]).with_description("Control both relay and usb or only the relay with the physical switch button"),
        e::numeric("overload_protection", access::ALL).with_unit("W").with_description("Maximum allowed load, turns off if exceeded").with_category("config").with_value_min(100).with_value_max(2500),
    ],

    from_zigbee: [fz::on_off(), lumi::fz_power(), lumi::fz_specific()],
    to_zigbee: [tz::on_off(), lumi::tz_switch_power_outage_memory(), lumi::tz_led_disabled_night(), lumi::tz_button_switch_mode(), lumi::tz_overload_protection(), lumi::tz_socket_button_lock()],

    extend: [lumi::zigbee_ota()],
});
