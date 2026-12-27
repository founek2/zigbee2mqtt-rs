// ROBB ROB_200-035-0 — 1 channel switch with power monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-035-0").

device(#{
    zigbee_model: ["ROB_200-035-0"],
    model: "ROB_200-035-0",
    vendor: "ROBB",
    description: "1 channel switch with power monitoring",

    exposes: [
        e::switch_(),
        e::power(),
        e::current(),
        e::voltage(),
        e::energy(),
    ],

    from_zigbee: [fz::electrical_measurement(), fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        reporting::rms_current(#{ endpoint: 1 }),
        reporting::active_power(#{ endpoint: 1 }),
        reporting::rms_voltage(#{ endpoint: 1 }),
        reporting::current_summ_delivered(#{ endpoint: 1 }),
    ],
});
