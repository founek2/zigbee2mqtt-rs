// Legrand 067772 — Double wired switch with neutral
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "067772").

device(#{
    zigbee_model: [" NLIS - Double light switch\u0000\u0000\u0000\u0000"],
    model: "067772",
    vendor: "Legrand",
    description: "Double wired switch with neutral",
    ota: true,

    exposes: [
        e::binary("led_in_dark", access::ALL, "ON", "OFF").with_description("Enables the built-in LED allowing to see the switch in the dark").with_category("config"),
        e::binary("led_if_on", access::ALL, "ON", "OFF").with_description("Enables the LED on activity").with_category("config"),
    ],

    from_zigbee: [fz::identify(), legrand::fz_binary_input_on_off(), legrand::fz_cluster_fc01()],
    to_zigbee: [legrand::tz_identify(), legrand::tz_led_mode()],

    extend: [
        legrand::devices_cluster(),
        device_endpoints(#{ endpoints: [["left", 2], ["right", 1]] }),
        on_off(#{ configure_reporting: true, endpoint_names: ["left", "right"] }),
    ],
});
