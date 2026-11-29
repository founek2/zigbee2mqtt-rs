// SONOFF ZBMicro — Zigbee USB repeater plug
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["ZBMicro"],
    model: "ZBMicro",
    vendor: "SONOFF",
    description: "Zigbee USB repeater plug",
    ota: true,
    extend: [
        on_off(),
        sonoff::ewelink_cluster(),
        binary(#{
            name: "rf_turbo_mode",
            cluster: sonoff::CLUSTER,
            attribute: "radioPowerWithManuCode",
            manufacturer_code: sonoff::MANUFACTURER_CODE,
            description: "Enable/disable Radio power turbo mode",
            value_off: [false, 0x09],
            value_on: [true, 0x14],
            entity_category: "config",
        }),
        sonoff::inching_control_set(),
    ],
    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 1, 1800, 0),
        zcl::read(sonoff::CLUSTER, ["radioPowerWithManuCode"], #{ endpoint: 1, manufacturer_code: sonoff::MANUFACTURER_CODE }),
    ],
});
