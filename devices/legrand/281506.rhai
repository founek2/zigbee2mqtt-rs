// Legrand 281506 — Triple light switch
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "281506").

device(#{
    zigbee_model: ["NLIS - Triple light switch"],
    model: "281506",
    vendor: "Legrand",
    description: "Triple light switch",
    ota: true,

    exposes: [
        e::binary("led_in_dark", access::ALL, "ON", "OFF").with_description("Enables the built-in LED allowing to see the switch in the dark").with_category("config"),
        e::binary("led_if_on", access::ALL, "ON", "OFF").with_description("Enables the LED on activity").with_category("config"),
    ],

    from_zigbee: [fz::identify(), legrand::fz_binary_input_on_off(), legrand::fz_cluster_fc01()],
    to_zigbee: [legrand::tz_identify(), legrand::tz_led_mode()],

    extend: [
        legrand::devices_cluster(),
        device_endpoints(#{ endpoints: [["right", 1], ["center", 2], ["left", 3]] }),
        on_off(#{ configure_reporting: true, endpoint_names: ["right", "center", "left"] }),
    ],
});
