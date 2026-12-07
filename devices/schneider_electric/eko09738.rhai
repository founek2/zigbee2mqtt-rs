// Schneider Electric EKO09738 — Zigbee smart socket with power meter
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "EKO09738").

import "local";

device(#{
    zigbee_model: ["SOCKET/OUTLET/2"],
    model: "EKO09738",
    vendor: "Schneider Electric",
    description: "Zigbee smart socket with power meter",
    white_label: [
        #{ vendor: "ELKO", model: "EKO09738", description: "SmartStikk" },
    ],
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

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 6 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 6 }),
        zcl::bind("seMetering", #{ endpoint: 6 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 6 }),
        zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acCurrentMultiplier"], #{ endpoint: 6 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 6 }),
    ],
});
