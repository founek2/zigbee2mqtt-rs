// Aurora Lighting AU-A1ZBDSS — Double smart socket UK
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1ZBDSS").

device(#{
    zigbee_model: ["DoubleSocket50AU"],
    model: "AU-A1ZBDSS",
    vendor: "Aurora Lighting",
    description: "Double smart socket UK",
    ota: true,
    endpoints: #{ left: 1, right: 2 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("left"),
        e::switch_().with_endpoint("right"),
        e::power().with_endpoint("left"),
        e::power().with_endpoint("right"),
        e::numeric("brightness", access::ALL).with_description("Brightness of this backlight LED").with_value_min(0).with_value_max(254),
    ],

    from_zigbee: [fz::identify(), fz::on_off(), fz::electrical_measurement(), fz::brightness()],
    to_zigbee: [#{ key: ["brightness"], options: [e::transition()],
           // the backlight LED
           convert_set: |key, value, meta| #{
               actions: [zcl::command("genLevelCtrl", "moveToLevel", #{ level: value, transtime: 0, optionsMask: 0, optionsOverride: 0 })],
               state: #{ brightness: value },
           },
           convert_get: |key, meta| [zcl::read("genLevelCtrl", ["currentLevel"])] }, tz::on_off()],

    configure: [
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
    ],
});
