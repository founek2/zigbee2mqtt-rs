// Schwaiger ZHS-15 — Power socket on/off with power consumption monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/schwaiger.ts, "ZHS-15").

device(#{
    zigbee_model: ["SPW35Z-D0"],
    model: "ZHS-15",
    vendor: "Schwaiger",
    description: "Power socket on/off with power consumption monitoring",

    exposes: [
        e::switch_(),
        e::power(),
        e::current(),
        e::voltage(),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1 }),
        reporting::rms_voltage(#{ endpoint: 1 }),
        reporting::rms_current(#{ endpoint: 1 }),
        reporting::active_power(#{ endpoint: 1 }),
    ],
});
