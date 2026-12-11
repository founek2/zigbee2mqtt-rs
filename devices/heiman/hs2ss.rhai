// Heiman HS2SS — Smart scene switch
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS2SS").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "SceneSwitch-EM-3.0", manufacturer_name: "HEIMAN" },
        #{ model_id: "SceneSwitch-EF-3.0", manufacturer_name: "HEIMAN" },
    ],
    model: "HS2SS",
    vendor: "Heiman",
    description: "Smart scene switch",

    exposes: [
        e::battery(),
        e::action(["cinema", "at_home", "sleep", "go_out", "repast"]),
    ],

    from_zigbee: [fz::battery(), local::fz_heiman_scenes()],

    extend: [
        local::specific_scenes_cluster(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("heimanSpecificScenes", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
