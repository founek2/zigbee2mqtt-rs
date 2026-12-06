// Legrand WNAL50/WNRL50 — Smart dimmer switch with Netatmo
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "WNAL50/WNRL50").

device(#{
    zigbee_model: ["Hospitality dimmer switch"],
    model: "WNAL50/WNRL50",
    vendor: "Legrand",
    description: "Smart dimmer switch with Netatmo",
    ota: true,

    exposes: [
        e::numeric("ballast_minimum_level", access::ALL).with_description("Specifies the minimum brightness value").with_value_min(1).with_value_max(254),
        e::numeric("ballast_maximum_level", access::ALL).with_description("Specifies the maximum brightness value").with_value_min(1).with_value_max(254),
        e::binary("device_mode", access::ALL, "dimmer_on", "dimmer_off").with_description("Allow the device to change brightness"),
        e::binary("led_in_dark", access::ALL, "ON", "OFF").with_description("Enables the built-in LED allowing to see the switch in the dark").with_category("config"),
        e::binary("led_if_on", access::ALL, "ON", "OFF").with_description("Enables the LED on activity").with_category("config"),
    ],

    from_zigbee: [fz::identify(), fz::lighting_ballast_configuration(), legrand::fz_cluster_fc01()],
    to_zigbee: [legrand::tz_led_mode(), legrand::tz_legrand_device_mode(), legrand::tz_identify(), tz::ballast_config()],

    extend: [
        legrand::devices_cluster(),
        light(#{ configure_reporting: true }),
    ],

    configure: [
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("genBinaryInput", #{ endpoint: 1 }),
        zcl::bind("lightingBallastCfg", #{ endpoint: 1 }),
    ],
});
