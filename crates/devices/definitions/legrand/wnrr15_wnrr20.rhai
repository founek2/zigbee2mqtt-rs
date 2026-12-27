// Legrand WNRR15/WNRR20 — Outlet with power consumption monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "WNRR15/WNRR20").

device(#{
    zigbee_model: [" Mobile outlet\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000"],
    model: "WNRR15/WNRR20",
    vendor: "Legrand",
    description: "Outlet with power consumption monitoring",
    white_label: [
        #{ vendor: "Legrand", model: "064887", description: "Mobile outlet" },
    ],
    ota: true,

    exposes: [
        e::switch_(),
        e::action(["identify"]),
        e::power(),
        e::power_apparent(),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::enum_("identify", access::SET, ["identify"]).with_description("Blinks the built-in LED to make it easier to identify the device").with_category("config"),
        e::binary("led_in_dark", access::ALL, "ON", "OFF").with_description("Enables the built-in LED allowing to see the switch in the dark").with_category("config"),
        e::binary("led_if_on", access::ALL, "ON", "OFF").with_description("Enables the LED on activity").with_category("config"),
    ],

    from_zigbee: [fz::identify(), fz::on_off(), fz::electrical_measurement(), fz::power_on_behavior(), legrand::fz_cluster_fc01()],
    to_zigbee: [tz::on_off(), legrand::tz_led_mode(), legrand::tz_identify(), tz::power_on_behavior()],

    extend: [
        legrand::devices_cluster(),
    ],

    configure: [
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1 }),
        reporting::active_power(#{ endpoint: 1 }),
        zcl::optional(reporting::apparent_power(#{ endpoint: 1 })),
    ],
});
