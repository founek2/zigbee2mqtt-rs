// Schneider Electric E8333SRY800ZB_NEW — Wiser AvatarOn 3G onoff switch
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "E8333SRY800ZB_NEW").

device(#{
    zigbee_model: ["A3N33SR800ZB_xx_C1"],
    model: "E8333SRY800ZB_NEW",
    vendor: "Schneider Electric",
    description: "Wiser AvatarOn 3G onoff switch",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 10], ["l2", 11], ["l3", 12]] }),
        on_off(#{ endpoint_names: ["l1", "l2", "l3"], power_on_behavior: false }),
        custom_cluster("visaConfiguration", 64516, #{ "indicatorLuminanceLevel": #{ id: 0, type: 32, manufacturer_code: 4190 }, "indicatorColor": #{ id: 1, type: 32, manufacturer_code: 4190 }, "indicatorMode": #{ id: 2, type: 32, manufacturer_code: 4190 }, "motorTypeChannel1": #{ id: 3, type: 32, manufacturer_code: 4190 }, "motorTypeChannel2": #{ id: 4, type: 32, manufacturer_code: 4190 }, "curtainStatusChannel1": #{ id: 5, type: 32, manufacturer_code: 4190 }, "curtainStatusChannel2": #{ id: 6, type: 32, manufacturer_code: 4190 }, "key1EventNotification": #{ id: 32, type: 32, manufacturer_code: 4190 }, "key2EventNotification": #{ id: 33, type: 32, manufacturer_code: 4190 }, "key3EventNotification": #{ id: 34, type: 32, manufacturer_code: 4190 }, "key4EventNotification": #{ id: 35, type: 32, manufacturer_code: 4190 } }, #{ manufacturer_code: 4190 }),
        enum_lookup(#{ name: "indicator_mode", lookup: [["reverse_with_load", 0], ["consistent_with_load", 1], ["always_off", 2], ["always_on", 3]], cluster: "visaConfiguration", attribute: "indicatorMode", description: "Set indicator mode for switch" }),
    ],
});
