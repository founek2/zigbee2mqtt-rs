// Code local to herdsman's src/devices/simon.ts. Scripts use it with `import "local";`.

// remapNeutralNonNeutral(neutralModel, nonNeutralModel): the configure of the i7 switches,
// which report a temporary S2100-100x model ID after pairing; a mains powered router is the
// neutral model, an end device without a known power source the one without neutral.
fn remap_neutral_non_neutral(neutral, non_neutral) {
    zcl::if_device(#{ power_source: ["Mains (single phase)"], type: ["Router"], all: true },
        [zcl::set_model_id(neutral)],
        [zcl::if_device(#{ power_source: ["Unknown"], type: ["EndDevice"], all: true },
            [zcl::set_model_id(non_neutral)], [])])
}
