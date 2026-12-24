// Legrand 067797 — Dimmer switch with neutral
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "067797").

device(#{
    fingerprint: [
        #{ model_id: " Dimmer switch with neutral\u0000\u0000\u0000\u0000", manufacturer_name: " Legrand\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000" },
    ],
    model: "067797",
    vendor: "Legrand",
    description: "Dimmer switch with neutral",
    white_label: [
        #{ vendor: "Legrand", model: "600090A" },
    ],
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
    to_zigbee: [
        legrand::tz_led_mode(),
        legrand::tz_legrand_device_mode(),
        legrand::tz_identify(),
        tz::ballast_config(),
        // tzLegrand.light_state_device_mode_aware: the level control cluster doesn't answer in
        // relay mode (`dimmer_off`), so on / off is plain tz.on_off there
        #{ key: ["state"], options: [e::transition()],
           convert_set: |key, value, meta| if meta.state.device_mode == "dimmer_off" {
               tz::on_off().convert_set(key, value, meta)
           } else {
               tz::light_onoff_brightness().convert_set(key, value, meta)
           },
           convert_get: |key, meta| tz::light_onoff_brightness().convert_get(key, meta) },
    ],

    extend: [
        legrand::devices_cluster(),
        light(#{ configure_reporting: true }),
    ],

    configure: [
        zcl::bind("genBinaryInput", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("lightingBallastCfg", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
