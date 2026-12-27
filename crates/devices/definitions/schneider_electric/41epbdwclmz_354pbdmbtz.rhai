// Schneider Electric 41EPBDWCLMZ/354PBDMBTZ — Wiser 40/300-Series Module Dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "41EPBDWCLMZ/354PBDMBTZ").

device(#{
    zigbee_model: ["CH/DIMMER/1"],
    model: "41EPBDWCLMZ/354PBDMBTZ",
    vendor: "Schneider Electric",
    description: "Wiser 40/300-Series Module Dimmer",
    ota: true,
    endpoints: #{ smart: 21 },
    multi_endpoint: true,

    exposes: [
        e::light().with_brightness().with_level_config(["on_level", "current_level_startup"]),
        e::numeric("ballast_minimum_level", access::ALL).with_description("Specifies the minimum light output of the ballast").with_value_min(1).with_value_max(254),
        e::numeric("ballast_maximum_level", access::ALL).with_description("Specifies the maximum light output of the ballast").with_value_min(1).with_value_max(254),
    ],

    from_zigbee: [fz::on_off(), fz::brightness(), fz::level_config(), fz::lighting_ballast_configuration()],
    to_zigbee: [tz::light_onoff_brightness(), tz::level_config(), tz::ballast_config(), tz::ignore("transition")],

    extend: [
        custom_cluster("manuSpecificSchneiderLightSwitchConfiguration", 65303, #{ "ledIndication": #{ id: 0, type: 48, write: true, max: 255 }, "upSceneID": #{ id: 16, type: 32, write: true, max: 255 }, "upGroupID": #{ id: 17, type: 33, write: true, max: 65535 }, "downSceneID": #{ id: 32, type: 32, write: true, max: 255 }, "downGroupID": #{ id: 33, type: 33, write: true, max: 65535 }, "switchActions": #{ id: 1, type: 48, write: true, max: 255 } }, #{ manufacturer_code: 4190 }),
        enum_lookup(#{ name: "indicator_mode", lookup: [["reverse_with_load", 2], ["consistent_with_load", 0], ["always_off", 3], ["always_on", 1], ["flash_on_click", 4]], cluster: "manuSpecificSchneiderLightSwitchConfiguration", attribute: "ledIndication", description: "Set Indicator Mode for smart switch.", endpoint_name: "smart" }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 3 }),
        zcl::bind("lightingBallastCfg", #{ endpoint: 3 }),
        reporting::on_off(#{ endpoint: 3 }),
        reporting::brightness(#{ endpoint: 3 }),
    ],
});
