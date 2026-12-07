// BTicino K4003C/L4003C/N4003C/NT4003C — Light switch with neutral
// Port of the zigbee-herdsman-converters definition (src/devices/bticino.ts, "K4003C/L4003C/N4003C/NT4003C").

device(#{
    zigbee_model: [" Light switch with neutral\u0000\u0000\u0000\u0000\u0000"],
    model: "K4003C/L4003C/N4003C/NT4003C",
    vendor: "BTicino",
    description: "Light switch with neutral",
    ota: true,

    exposes: [
        e::switch_(),
        e::action(["identify", "on", "off"]),
        e::enum_("identify", access::SET, ["identify"]).with_description("Blinks the built-in LED to make it easier to identify the device").with_category("config"),
        e::binary("led_in_dark", access::ALL, "ON", "OFF").with_description("Enables the built-in LED allowing to see the switch in the dark").with_category("config"),
        e::binary("led_if_on", access::ALL, "ON", "OFF").with_description("Enables the LED on activity").with_category("config"),
    ],

    from_zigbee: [fz::identify(), fz::on_off(), #{ cluster: "genBinaryInput", types: ["attributeReport"], convert: |msg, meta| #{ action: if msg.data.presentValue == 1 { "off" } else { "on" } } }, legrand::fz_cluster_fc01()],
    to_zigbee: [tz::on_off(), legrand::tz_led_mode(), legrand::tz_identify()],

    extend: [
        legrand::devices_cluster(),
    ],

    configure: [
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genBinaryInput", #{ endpoint: 1 }),
    ],
});
