// DIYRuZ FreePad_LeTV_8 — LeTV 8key FreePad mod
// Port of the zigbee-herdsman-converters definition (src/devices/diyruz.ts, "FreePad_LeTV_8").

import "local";

device(#{
    zigbee_model: ["FreePad_LeTV_8"],
    model: "FreePad_LeTV_8",
    vendor: "DIYRuZ",
    description: "LeTV 8key FreePad mod",
    endpoints: #{ button_1: 1, button_2: 2, button_3: 3, button_4: 4, button_5: 5, button_6: 6, button_7: 7, button_8: 8 },

    exposes: [
        e::battery(),
        e::action(["*_single", "*_double", "*_triple", "*_quadruple", "*_release"]),
    ] + local::freepad_switch_exposes(8),

    from_zigbee: [
        local::fz_freepad_clicks(),
        local::fz_freepad_config(),
        fz::battery(),
    ],
    to_zigbee: [
        local::tz_freepad_on_off_config(),
    ],

    configure: local::configure_freepad(),
});
