// ShinaSystem SBM300ZB1 — SiHAS remote control
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "SBM300ZB1").

import "local";

device(#{
    zigbee_model: ["SBM300ZB1"],
    model: "SBM300ZB1",
    vendor: "ShinaSystem",
    description: "SiHAS remote control",
    ota: true,

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::action(["single", "double", "long"]),
    ],

    from_zigbee: [fz::battery(#{ voltage_to_percentage: "3V_2100" }), local::fz_sihas_action()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
