// Centralite 4257050-RZHAC — 3-Series smart outlet
// Port of the zigbee-herdsman-converters definition (src/devices/centralite.ts, "4257050-RZHAC").

device(#{
    zigbee_model: ["4257050-RZHAC"],
    model: "4257050-RZHAC",
    vendor: "Centralite",
    description: "3-Series smart outlet",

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
        zcl::attempt([
            reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1 }),
        ], [
            zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1, acPowerMultiplier: 1, acPowerDivisor: 10 }, #{ endpoint: 1 }),
        ]),
        reporting::rms_voltage(#{ endpoint: 1, change: 2 }),
        reporting::rms_current(#{ endpoint: 1, change: 10 }),
        reporting::active_power(#{ endpoint: 1, change: 2 }),
    ],
});
