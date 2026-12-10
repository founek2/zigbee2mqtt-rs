// CTM Lyng mTouch_Dim — mTouch Dim OP, touch dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/ctm.ts, "mTouch_Dim").

device(#{
    zigbee_model: ["mTouch Dim", "DimmerPille"],
    model: "mTouch_Dim",
    vendor: "CTM Lyng",
    description: "mTouch Dim OP, touch dimmer",
    disable_default_response: true,
    white_label: [
        #{ vendor: "CTM Lyng", model: "CTM_DimmerPille", description: "CTM Lyng DimmerPille", fingerprint: [#{ model_id: "DimmerPille" }] },
    ],
    ota: true,

    exposes: [
        e::light().with_brightness(),
        e::numeric("ballast_minimum_level", access::ALL).with_description("Specifies the minimum brightness value").with_value_min(1).with_value_max(99),
        e::numeric("ballast_maximum_level", access::ALL).with_description("Specifies the maximum brightness value").with_value_min(1).with_value_max(99),
        e::numeric("ballast_power_on_level", access::ALL).with_description("Specifies the initialisation light level. Can not be set lower than \"ballast_minimum_level\"").with_value_min(1).with_value_max(99),
    ],

    from_zigbee: [fz::on_off(), fz::brightness(), fz::lighting_ballast_configuration()],
    to_zigbee: [tz::on_off(), tz::light_onoff_brightness(), tz::light_brightness_move(), tz::ballast_config()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("lightingBallastCfg", #{ endpoint: 1 }),
        zcl::read("genOnOff", ["onOff"], #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("genLevelCtrl", ["currentLevel"], #{ endpoint: 1 }),
        zcl::report("genLevelCtrl", "currentLevel", 1, 3600, 1, #{ endpoint: 1 }),
        zcl::read("lightingBallastCfg", ["minLevel", "maxLevel", "powerOnLevel"], #{ endpoint: 1 }),
        zcl::report("lightingBallastCfg", "minLevel", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("lightingBallastCfg", "maxLevel", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("lightingBallastCfg", "powerOnLevel", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
