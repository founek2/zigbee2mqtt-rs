// Schneider Electric E8334RWMZB — Wiser AvatarOn 4K Freelocate
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "E8334RWMZB").

import "local";

device(#{
    zigbee_model: ["E8334RWMZB"],
    model: "E8334RWMZB",
    vendor: "Schneider Electric",
    description: "Wiser AvatarOn 4K Freelocate",

    exposes: [
        e::enum_("action", access::STATE, ["key1", "key2", "key3", "key4"]).with_description("Last Visa key pressed").with_category("diagnostic"),
    ],

    extend: [
        custom_cluster("visaConfiguration", 64516, #{ "indicatorLuminanceLevel": #{ id: 0, type: 32 }, "indicatorColor": #{ id: 1, type: 32 }, "indicatorMode": #{ id: 2, type: 32 }, "motorTypeChannel1": #{ id: 3, type: 32 }, "motorTypeChannel2": #{ id: 4, type: 32 }, "curtainStatusChannel1": #{ id: 5, type: 32 }, "curtainStatusChannel2": #{ id: 6, type: 32 }, "key1EventNotification": #{ id: 32, type: 32 }, "key2EventNotification": #{ id: 33, type: 32 }, "key3EventNotification": #{ id: 34, type: 32 }, "key4EventNotification": #{ id: 35, type: 32 } }, #{ manufacturer_code: 4190 }),
        enum_lookup(#{ name: "indicator_luminance_level", lookup: [["0", 5], ["20", 4], ["40", 3], ["60", 2], ["80", 1], ["100", 0]], cluster: "visaConfiguration", attribute: "indicatorLuminanceLevel", description: "Set indicator luminance Level" }),
        enum_lookup(#{ name: "indicator_color", lookup: [["white", 0], ["blue", 1]], cluster: "visaConfiguration", attribute: "indicatorColor", description: "Set indicator color" }),
        local::visa_key_event_notification(),
        local::visa_key_event_notification(),
        local::visa_key_event_notification(),
        local::visa_key_event_notification(),
    ],
});
