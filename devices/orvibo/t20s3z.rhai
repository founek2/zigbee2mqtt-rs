// ORVIBO T20S3Z — MixSwitch 3 gangs
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "T20S3Z").

import "local";

device(#{
    zigbee_model: ["cef8701bb8664a67a83033c071ef05f2"],
    model: "T20S3Z",
    vendor: "ORVIBO",
    description: "MixSwitch 3 gangs",

    exposes: [
        e::action(["button_1_click", "button_1_hold", "button_1_release", "button_2_click", "button_2_hold", "button_2_release", "button_3_click", "button_3_hold", "button_3_release"]),
    ],

    from_zigbee: [local::fz_orvibo_raw_2()],
});
