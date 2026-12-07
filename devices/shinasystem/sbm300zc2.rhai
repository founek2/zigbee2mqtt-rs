// ShinaSystem SBM300ZC2 — SiHAS remote control 2 button
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "SBM300ZC2").

import "local";

device(#{
    zigbee_model: ["SBM300ZC2"],
    model: "SBM300ZC2",
    vendor: "ShinaSystem",
    description: "SiHAS remote control 2 button",
    ota: true,
    multi_endpoint: true,

    exposes: [
        e::action(["1_single", "1_double", "1_long", "2_single", "2_double", "2_long"]),
        e::battery(),
        e::battery_voltage(),
    ],

    from_zigbee: [local::fz_sihas_action(), fz::battery(#{ voltage_to_percentage: "3V_2100" })],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 30, 21600, 1, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
    ],
});
