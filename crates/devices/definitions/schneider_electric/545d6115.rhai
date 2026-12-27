// Schneider Electric 545D6115 — LK FUGA wiser wireless socket outlet
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "545D6115").

import "local";

device(#{
    zigbee_model: ["LK/OUTLET/1"],
    model: "545D6115",
    vendor: "Schneider Electric",
    description: "LK FUGA wiser wireless socket outlet",

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
        e::current(),
        e::voltage(),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_description("Controls the behaviour when the device is powered on"),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement(), local::fz_eko09738_metering(), fz::power_on_behavior()],
    to_zigbee: [tz::on_off(), tz::power_on_behavior()],

    extend: [
        custom_cluster("manuSpecificSchneiderFanSwitchConfiguration", 64516, #{ "ledIndication": #{ id: 2, type: 32, write: true, max: 255 }, "ledOrientation": #{ id: 96, type: 32, write: true, max: 255 } }, #{ manufacturer_code: 4190 }),
        enum_lookup(#{ name: "indicator_mode", lookup: [["reverse_with_load", 0], ["consistent_with_load", 1], ["always_off", 2], ["always_on", 3]], cluster: "manuSpecificSchneiderFanSwitchConfiguration", attribute: "ledIndication", description: "Set indicator mode" }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 6 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 6 }),
        zcl::bind("seMetering", #{ endpoint: 6 }),
        reporting::on_off(#{ endpoint: 6 }),
        zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acCurrentMultiplier"], #{ endpoint: 6 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 6 }),
        zcl::report("seMetering", "currentSummDelivered", 60, 3600, 1, #{ endpoint: 6 }),
    ],
});
