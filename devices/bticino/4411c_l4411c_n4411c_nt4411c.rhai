// BTicino 4411C/L4411C/N4411C/NT4411C — Dimmer switch with neutral
// Port of the zigbee-herdsman-converters definition (src/devices/bticino.ts, "4411C/L4411C/N4411C/NT4411C").

device(#{
    zigbee_model: [" Dimmer switch with neutral\u0000\u0000\u0000\u0000"],
    model: "4411C/L4411C/N4411C/NT4411C",
    vendor: "BTicino",
    description: "Dimmer switch with neutral",
    ota: true,

    exposes: [
        e::numeric("ballast_minimum_level", access::ALL).with_description("Specifies the minimum brightness value").with_value_min(1).with_value_max(254),
        e::numeric("ballast_maximum_level", access::ALL).with_description("Specifies the maximum brightness value").with_value_min(1).with_value_max(254),
        e::binary("device_mode", access::ALL, "dimmer_on", "dimmer_off").with_description("Allow the device to change brightness"),
        e::enum_("identify", access::SET, ["identify"]).with_description("Blinks the built-in LED to make it easier to identify the device").with_category("config"),
        e::binary("led_in_dark", access::ALL, "ON", "OFF").with_description("Enables the built-in LED allowing to see the switch in the dark").with_category("config"),
        e::binary("led_if_on", access::ALL, "ON", "OFF").with_description("Enables the LED on activity").with_category("config"),
    ],

    from_zigbee: [fz::identify(), fz::lighting_ballast_configuration(), legrand::fz_cluster_fc01()],
    to_zigbee: [legrand::tz_led_mode(), legrand::tz_legrand_device_mode(), legrand::tz_identify(), tz::ballast_config()],

    extend: [
        legrand::devices_cluster(),
        light(#{ configure_reporting: true }),
    ],
});
