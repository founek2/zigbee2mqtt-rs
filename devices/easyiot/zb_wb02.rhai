// easyiot ZB-WB02 — 2-button remote control
// Port of the zigbee-herdsman-converters definition (src/devices/easyiot.ts, "ZB-WB02").

import "local";

device(#{
    zigbee_model: ["ZB-WB02"],
    model: "ZB-WB02",
    vendor: "easyiot",
    description: "2-button remote control",

    exposes: [
        e::action(["1_single", "1_double", "1_long", "2_single", "2_double", "2_long"]),
        e::battery(),
    ],

    from_zigbee: [local::fz_easyiot_action()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 30, 1800, 1, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
    ],
});
