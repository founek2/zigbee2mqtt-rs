// easyiot ZB-WB01 — 1-button remote control
// Port of the zigbee-herdsman-converters definition (src/devices/easyiot.ts, "ZB-WB01").

import "local";

device(#{
    zigbee_model: ["ZB-WB01"],
    model: "ZB-WB01",
    vendor: "easyiot",
    description: "1-button remote control",

    exposes: [
        e::action(["1_single", "1_double", "1_long"]),
        e::battery(),
    ],

    from_zigbee: [local::fz_easyiot_action()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 30, 1800, 1, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
