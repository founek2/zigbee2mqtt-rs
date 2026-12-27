// Centralite 4256050-RZHAC — 3-Series smart outlet appliance module
// Port of the zigbee-herdsman-converters definition (src/devices/centralite.ts, "4256050-RZHAC").

device(#{
    zigbee_model: ["4256050-RZHAC"],
    model: "4256050-RZHAC",
    vendor: "Centralite",
    description: "3-Series smart outlet appliance module",

    exposes: [
        e::switch_(),
        e::power(),
        e::voltage(),
        e::current(),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acCurrentMultiplier", "acCurrentDivisor"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        reporting::rms_voltage(#{ endpoint: 1, change: 2 }),
        reporting::rms_current(#{ endpoint: 1, change: 10 }),
        reporting::active_power(#{ endpoint: 1, change: 2 }),
    ],
});
