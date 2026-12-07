// STREDA SN3-1TB5K-03/PW — Light and socket relay with buzzer, 4 buttons and doorbell push button
// Port of the zigbee-herdsman-converters definition (src/devices/streda.ts, "SN3-1TB5K-03/PW").

import "local";

device(#{
    zigbee_model: ["SN3-1TB5K-03/PW", "HNB-W-1TB5K-03/PW"],
    model: "SN3-1TB5K-03/PW",
    vendor: "STREDA",
    description: "Light and socket relay with buzzer, 4 buttons and doorbell push button",
    ota: true,

    exposes: [
        e::enum_("doorbell", access::SET, ["ring"]).with_description("Sounds the doorbell buzzer"),
    ],
    to_zigbee: [local::tz_doorbell()],

    extend: [
        device_endpoints(#{ endpoints: [["led", 2], ["socket", 3], ["button_1", 4], ["button_2", 5], ["light", 7], ["doorbell_button", 8]] }),
        on_off(#{ endpoint_names: ["socket", "light"], power_on_behavior: false }),
        light(#{ endpoint_names: ["led"], color: #{ modes: ["hs"] } }),
        action_enum_lookup(#{ cluster: "genMultistateInput", attribute: "presentValue", action_lookup: [["single_up", 1], ["double_up", 2], ["release_up", 3], ["hold_up", 4], ["single_down", 11], ["double_down", 12], ["release_down", 13], ["hold_down", 14]], endpoint_names: ["button_1", "button_2", "doorbell_button"] }),
    ],
});
