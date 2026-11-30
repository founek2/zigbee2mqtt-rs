// EDP PLUG EDP RE:DY — re:dy plug
// Port of the zigbee-herdsman-converters definition (src/devices/edp.ts, "PLUG EDP RE:DY").

device(#{
    zigbee_model: ["ZB-SmartPlug-1.0.0", "ZB-SmartPlugIR-1.0.0"],
    model: "PLUG EDP RE:DY",
    vendor: "EDP",
    description: "re:dy plug",

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
    ],

    from_zigbee: [fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 85 }),
        zcl::bind("seMetering", #{ endpoint: 85 }),
        zcl::save_attributes("seMetering", #{ divisor: 1000, multiplier: 1 }, #{ endpoint: 85 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 85 }),
        zcl::report("seMetering", "instantaneousDemand", 5, 3600, 1, #{ endpoint: 85 }),
    ],
});
