// Schneider Electric E8332SCN300ZB — Wiser AvatarOn 2G curtain switch
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "E8332SCN300ZB").

import "local";

device(#{
    zigbee_model: ["E8332SCN300ZB"],
    model: "E8332SCN300ZB",
    vendor: "Schneider Electric",
    description: "Wiser AvatarOn 2G curtain switch",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 10], ["l2", 11]] }),
        custom_cluster("visaConfiguration", 64516, #{ "indicatorLuminanceLevel": #{ id: 0, type: 32 }, "indicatorColor": #{ id: 1, type: 32 }, "indicatorMode": #{ id: 2, type: 32 }, "motorTypeChannel1": #{ id: 3, type: 32 }, "motorTypeChannel2": #{ id: 4, type: 32 }, "curtainStatusChannel1": #{ id: 5, type: 32 }, "curtainStatusChannel2": #{ id: 6, type: 32 }, "key1EventNotification": #{ id: 32, type: 32 }, "key2EventNotification": #{ id: 33, type: 32 }, "key3EventNotification": #{ id: 34, type: 32 }, "key4EventNotification": #{ id: 35, type: 32 } }, #{ manufacturer_code: 4190 }),
        enum_lookup(#{ name: "indicator_luminance_level", lookup: [["0", 5], ["20", 4], ["40", 3], ["60", 2], ["80", 1], ["100", 0]], cluster: "visaConfiguration", attribute: "indicatorLuminanceLevel", description: "Set indicator luminance Level" }),
        enum_lookup(#{ name: "indicator_color", lookup: [["white", 0], ["blue", 1]], cluster: "visaConfiguration", attribute: "indicatorColor", description: "Set indicator color" }),
        enum_lookup(#{ name: "indicator_mode", lookup: [["reverse_with_load", 0], ["consistent_with_load", 1], ["always_off", 2], ["always_on", 3]], cluster: "visaConfiguration", attribute: "indicatorMode", description: "Set indicator mode for switch" }),
        local::visa_wiser_curtain(["l1", "l2"]),
        enum_lookup(#{ name: "motor_type_1", lookup: [["ac_motor", 0], ["pulse_motor", 1]], cluster: "visaConfiguration", attribute: "motorTypeChannel1", description: "Set motor type for channel 1" }),
        enum_lookup(#{ name: "motor_type_2", lookup: [["ac_motor", 0], ["pulse_motor", 1]], cluster: "visaConfiguration", attribute: "motorTypeChannel2", description: "Set motor type for channel 2" }),
        enum_lookup(#{ access: "STATE", name: "curtain_status_1", lookup: [["stop", 0], ["opening", 1], ["closing", 2]], cluster: "visaConfiguration", attribute: "curtainStatusChannel1", description: "Set curtain status for channel 1" }),
        enum_lookup(#{ access: "STATE", name: "curtain_status_2", lookup: [["stop", 0], ["opening", 1], ["closing", 2]], cluster: "visaConfiguration", attribute: "curtainStatusChannel2", description: "Set curtain status for channel 2" }),
    ],
});
