// Vesternet VES-ZB-SWI-015 — Zigbee 2 channel switch
// Port of the zigbee-herdsman-converters definition (src/devices/vesternet.ts, "VES-ZB-SWI-015").

device(#{
    fingerprint: [
        #{ model_id: "ON/OFF(2CH)", sw_build_id: "2.5.3_r2" },
        #{ model_id: "ON/OFF(2CH)", sw_build_id: "2.9.2_r3" },
    ],
    model: "VES-ZB-SWI-015",
    vendor: "Vesternet",
    description: "Zigbee 2 channel switch",
    white_label: [
        #{ vendor: "Sunricher", model: "SR-ZG9101SAC-HP-SWITCH-2CH" },
    ],
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["power", "energy", "current", "voltage"],

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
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
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 2 }),
        zcl::if_device(#{ sw_build_id: ["2.9.2_r3"] }, [
            zcl::bind("haElectricalMeasurement", #{ endpoint: 11 }),
            zcl::bind("seMetering", #{ endpoint: 11 }),
            reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 11 }),
            reporting::active_power(#{ endpoint: 11 }),
            reporting::rms_current(#{ endpoint: 11, min: 10, change: 10 }),
            reporting::rms_voltage(#{ endpoint: 11, min: 10 }),
            reporting::read_metering_multiplier_divisor(#{ endpoint: 11 }),
        ], [
            zcl::if_device(#{ sw_build_id: ["2.5.3_r2"] }, [
                zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
                zcl::bind("seMetering", #{ endpoint: 1 }),
                reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1 }),
                reporting::active_power(#{ endpoint: 1 }),
                reporting::rms_current(#{ endpoint: 1, min: 10, change: 10 }),
                reporting::rms_voltage(#{ endpoint: 1, min: 10 }),
                reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
                reporting::current_summ_delivered(#{ endpoint: 1 }),
            ], []),
        ]),
    ],
});
