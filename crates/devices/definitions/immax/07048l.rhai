// Immax 07048L — NEO SMART plug
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07048L").

device(#{
    zigbee_model: ["Plug-230V-ZB3.0"],
    model: "07048L",
    vendor: "Immax",
    description: "NEO SMART plug",

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        reporting::current_summ_delivered(#{ endpoint: 1 }),
        reporting::active_power(#{ endpoint: 1, change: 5 }),
    ],
});
