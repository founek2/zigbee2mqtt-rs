// Tuya U86KCJ-ZP — Smart 6 key scene wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "U86KCJ-ZP").

import "local";

device(#{
    zigbee_model: ["HY0017", "005f0c3b"],
    model: "U86KCJ-ZP",
    vendor: "Tuya",
    description: "Smart 6 key scene wall switch",

    exposes: [
        e::action(["scene_1", "scene_2", "scene_3", "scene_4", "scene_5", "scene_6"]),
    ],

    from_zigbee: [local::fz_scenes_recall_scene_65029()],
});
