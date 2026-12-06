// Schneider Electric E8332DST350ZB — Wiser AvatarOn 2G dimmer switch
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "E8332DST350ZB").

device(#{
    zigbee_model: ["E8332DST350ZB"],
    model: "E8332DST350ZB",
    vendor: "Schneider Electric",
    description: "Wiser AvatarOn 2G dimmer switch",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 10], ["l2", 11]] }),
        light(#{ endpoint_names: ["l1", "l2"], effect: false, color: false, power_on_behavior: false, configure_reporting: true }),
        custom_cluster("visaConfiguration", 64516, #{ "indicatorLuminanceLevel": #{ id: 0, type: 48, manufacturer_code: 4190 }, "indicatorColor": #{ id: 1, type: 48, manufacturer_code: 4190 }, "indicatorMode": #{ id: 2, type: 48, manufacturer_code: 4190 }, "motorTypeChannel1": #{ id: 3, type: 32, manufacturer_code: 4190 }, "motorTypeChannel2": #{ id: 4, type: 32, manufacturer_code: 4190 }, "curtainStatusChannel1": #{ id: 5, type: 32, manufacturer_code: 4190 }, "curtainStatusChannel2": #{ id: 6, type: 32, manufacturer_code: 4190 }, "key1EventNotification": #{ id: 32, type: 32, manufacturer_code: 4190 }, "key2EventNotification": #{ id: 33, type: 32, manufacturer_code: 4190 }, "key3EventNotification": #{ id: 34, type: 32, manufacturer_code: 4190 }, "key4EventNotification": #{ id: 35, type: 32, manufacturer_code: 4190 } }, #{ manufacturer_code: 4190 }),
        enum_lookup(#{ name: "indicator_luminance_level", lookup: [["0", 5], ["20", 4], ["40", 3], ["60", 2], ["80", 1], ["100", 0]], cluster: "visaConfiguration", attribute: "indicatorLuminanceLevel", description: "Set indicator luminance Level" }),
        enum_lookup(#{ name: "indicator_color", lookup: [["white", 0], ["blue", 1]], cluster: "visaConfiguration", attribute: "indicatorColor", description: "Set indicator color" }),
        enum_lookup(#{ name: "indicator_mode", lookup: [["reverse_with_load", 2], ["consistent_with_load", 0], ["always_off", 3], ["always_on", 1]], cluster: "visaConfiguration", attribute: "indicatorMode", description: "Set indicator mode for switch" }),
    ],
});
