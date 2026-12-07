// easyiot ZB-WB08 — 8-button remote control
// Port of the zigbee-herdsman-converters definition (src/devices/easyiot.ts, "ZB-WB08").

import "local";

device(#{
    zigbee_model: ["ZB-WB08"],
    model: "ZB-WB08",
    vendor: "easyiot",
    description: "8-button remote control",

    exposes: [
        e::action(["1_single", "1_double", "1_long", "2_single", "2_double", "2_long", "3_single", "3_double", "3_long", "4_single", "4_double", "4_long", "5_single", "5_double", "5_long", "6_single", "6_double", "6_long", "7_single", "7_double", "7_long", "8_single", "8_double", "8_long"]),
        e::battery(),
    ],

    from_zigbee: [local::fz_easyiot_action()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 30, 1800, 1, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
        zcl::bind("genOnOff", #{ endpoint: 5 }),
        zcl::bind("genOnOff", #{ endpoint: 6 }),
        zcl::bind("genOnOff", #{ endpoint: 7 }),
        zcl::bind("genOnOff", #{ endpoint: 8 }),
    ],
});
