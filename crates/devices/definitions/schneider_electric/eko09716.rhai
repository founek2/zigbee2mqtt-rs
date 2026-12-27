// Schneider Electric EKO09716 — Zigbee smart socket with power meter
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "EKO09716").

import "local";

device(#{
    zigbee_model: ["SOCKET/OUTLET/1"],
    model: "EKO09716",
    vendor: "Schneider Electric",
    description: "Zigbee smart socket with power meter",
    ota: true,

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_description("Controls the behaviour when the device is powered on"),
        e::current(),
        e::voltage(),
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
    ],
});
