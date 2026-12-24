// Centralite 4257050-ZHAC — 3-Series smart dimming outlet
// Port of the zigbee-herdsman-converters definition (src/devices/centralite.ts, "4257050-ZHAC").

import "local";

device(#{
    zigbee_model: ["4257050-ZHAC"],
    model: "4257050-ZHAC",
    vendor: "Centralite",
    description: "3-Series smart dimming outlet",

    exposes: [
        e::light().with_brightness(),
        e::power(),
        e::voltage(),
        e::current(),
    ],

    from_zigbee: [
        local::fz_restorable_brightness(),
        fz::on_off(),
        fz::electrical_measurement(),
    ],
    to_zigbee: [
        local::tz_light_onoff_restorable_brightness(),
        tz::ignore("transition"),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acCurrentMultiplier", "acCurrentDivisor"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 2, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 10, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 2, #{ endpoint: 1 }),
    ],
});
