// Aqara ZNQBCZ11LM — Smart wall outlet H2 (USB)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.plug.acn005").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.plug.acn005"],
    model: "ZNQBCZ11LM",
    vendor: "Aqara",
    description: "Smart wall outlet H2 (USB)",
    ota: true,
    endpoints: #{ relay: 1, usb: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["power", "energy"],

    exposes: [
        e::enum_("button_switch_mode", access::ALL, ["relay", "relay_and_usb"]).with_description("Control both relay and usb or only the relay with the physical switch button"),
    ],

    from_zigbee: [lumi::fz_specific()],
    to_zigbee: [lumi::tz_button_switch_mode()],

    extend: [
        lumi::zigbee_ota(),
        lumi::on_off(#{ power_outage_memory: "enum", endpoint_names: ["relay", "usb"] }),
        lumi::led_disabled_night(),
        lumi::power(),
        lumi::electricity_meter(),
        lumi::overload_protection(),
        lumi::button_lock(),
    ],
});
