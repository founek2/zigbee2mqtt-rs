// Legrand 067766 — Centralized ventilation switch
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "067766").

device(#{
    zigbee_model: [" Centralized ventilation SW", " Centralized ventilation SW\u0000\u0000\u0000\u0000"],
    model: "067766",
    vendor: "Legrand",
    description: "Centralized ventilation switch",
    ota: true,

    exposes: [
        e::switch_(),
        e::action(["identify"]),
        e::binary("led_in_dark", access::ALL, "ON", "OFF").with_description("Enables the built-in LED allowing to see the switch in the dark").with_category("config"),
        e::binary("led_if_on", access::ALL, "ON", "OFF").with_description("Enables the LED on activity").with_category("config"),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
    ],

    from_zigbee: [fz::identify(), fz::on_off(), fz::power_on_behavior(), legrand::fz_cluster_fc01()],
    to_zigbee: [tz::on_off(), legrand::tz_led_mode(), legrand::tz_identify(), tz::power_on_behavior()],

    extend: [
        legrand::devices_cluster(),
    ],

    configure: [
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
