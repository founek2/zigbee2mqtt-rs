// Heiman HS2DB — Smart doorbell button
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS2DB").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "DoorBell-EM", manufacturer_name: "HEIMAN" },
    ],
    model: "HS2DB",
    vendor: "Heiman",
    description: "Smart doorbell button",

    exposes: [
        e::battery(),
        e::action(["pressed"]),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::battery(), local::fz_heiman_doorbell_button()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
