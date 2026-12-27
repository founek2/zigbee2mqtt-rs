// Vesternet VES-ZB-HLD-017 — Zigbee high load switch
// Port of the zigbee-herdsman-converters definition (src/devices/vesternet.ts, "VES-ZB-HLD-017").

device(#{
    fingerprint: [
        #{ model_id: "ON/OFF -M", sw_build_id: "2.9.2_r54" },
        #{ model_id: "ON/OFF -M", sw_build_id: "2.9.2_r55" },
        #{ model_id: "ON/OFF -M", sw_build_id: "2.9.2_r56" },
    ],
    model: "VES-ZB-HLD-017",
    vendor: "Vesternet",
    description: "Zigbee high load switch",
    white_label: [
        #{ vendor: "Sunricher", model: "SR-ZG9101SAC-HP-SWITCH-B" },
    ],

    exposes: [
        e::switch_(),
        e::power(),
        e::current(),
        e::voltage(),
        e::energy(),
        e::enum_("power_on_behavior", access::ALL, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement(), fz::metering(), fz::power_on_behavior()],
    to_zigbee: [tz::on_off(), tz::power_on_behavior()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1 }),
        reporting::active_power(#{ endpoint: 1 }),
        reporting::rms_current(#{ endpoint: 1, min: 10, change: 10 }),
        reporting::rms_voltage(#{ endpoint: 1, min: 10 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        reporting::current_summ_delivered(#{ endpoint: 1 }),
    ],
});
