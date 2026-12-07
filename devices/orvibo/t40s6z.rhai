// ORVIBO T40S6Z — MixSwitch 6 gangs
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "T40S6Z").

import "local";

device(#{
    zigbee_model: ["bcb949e87e8c4ea6bc2803052dd8fbf5"],
    model: "T40S6Z",
    vendor: "ORVIBO",
    description: "MixSwitch 6 gangs",

    exposes: [
        e::action(["button_1_click", "button_1_hold", "button_1_release", "button_2_click", "button_2_hold", "button_2_release", "button_3_click", "button_3_hold", "button_3_release", "button_4_click", "button_4_hold", "button_4_release", "button_5_click", "button_5_hold", "button_5_release", "button_6_click", "button_6_hold", "button_6_release"]),
    ],

    from_zigbee: [local::fz_orvibo_raw_2()],
});
