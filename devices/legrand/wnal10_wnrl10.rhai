// Legrand WNAL10/WNRL10 — Smart switch with Netatmo
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "WNAL10/WNRL10").

device(#{
    zigbee_model: ["Hospitality on off switch"],
    model: "WNAL10/WNRL10",
    vendor: "Legrand",
    description: "Smart switch with Netatmo",
    ota: true,

    exposes: [
        e::switch_(),
        e::binary("led_in_dark", access::ALL, "ON", "OFF").with_description("Enables the built-in LED allowing to see the switch in the dark").with_category("config"),
        e::binary("led_if_on", access::ALL, "ON", "OFF").with_description("Enables the LED on activity").with_category("config"),
    ],

    from_zigbee: [fz::on_off(), legrand::fz_binary_input_on_off(), legrand::fz_cluster_fc01()],
    to_zigbee: [tz::on_off(), legrand::tz_led_mode()],

    extend: [
        legrand::devices_cluster(),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
