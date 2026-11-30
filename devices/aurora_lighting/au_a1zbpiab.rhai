// Aurora Lighting AU-A1ZBPIAB — Power plug Zigbee EU
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1ZBPIAB").

device(#{
    zigbee_model: ["SingleSocket50AU"],
    model: "AU-A1ZBPIAB",
    vendor: "Aurora Lighting",
    description: "Power plug Zigbee EU",

    exposes: [
        e::switch_(),
        e::power(),
        e::voltage(),
        e::current(),
    ],

    from_zigbee: [fz::identify(), fz::on_off(), fz::electrical_measurement()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
