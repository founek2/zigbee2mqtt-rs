// Tuya TS0026 — 6 button scene wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0026").

import "local";

// fzLocal.scene_recall
fn scene_recall() {
    #{ cluster: "genScenes", types: ["commandRecall"],
       convert: |msg, meta| {
           if already_processed(msg, meta) { return (); }
           let payload = #{ action: postfix_with_endpoint_name(`scene_${msg.data.sceneid}`, msg, meta) };
           add_action_group(payload, msg);
           payload
       } }
}

device(#{
    zigbee_model: ["TS0026"],
    model: "TS0026",
    vendor: "Tuya",
    description: "6 button scene wall switch",

    exposes: [
        e::action(["scene_1", "scene_2", "scene_3", "scene_4", "scene_5", "scene_6"]),
    ],

    from_zigbee: [local::fz_scenes_recall_scene_65029(), scene_recall()],
});
