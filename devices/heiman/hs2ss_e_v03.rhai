// Heiman HS2SS-E_V03 — Smart doorbell button
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS2SS-E_V03").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "DoorBell-EF-3.0", manufacturer_name: "HEIMAN" },
    ],
    model: "HS2SS-E_V03",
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
