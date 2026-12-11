// Leviton DG3HL-1BW — Indoor Decora smart Zigbee 3.0 certified plug-in dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/leviton.ts, "DG3HL-1BW").

device(#{
    zigbee_model: ["DG3HL"],
    model: "DG3HL-1BW",
    vendor: "Leviton",
    description: "Indoor Decora smart Zigbee 3.0 certified plug-in dimmer",
    ota: true,

    from_zigbee: [extend(#{ responders: [#{ cluster: "genLevelCtrl", types: ["attributeReport"], respond: |msg, meta| { let config = meta.state.level_config; if msg.data.currentLevel != () && msg.tsn == 1 && type_of(config) == "map" && config.execute_if_off == true { [zcl::write("genLevelCtrl", "options", "bitmap8", 1)] } else { [] } } }] })],

    extend: [
        custom_cluster("lightingBallastCfg", 769, #{ "powerOnLevel": #{ id: 18, type: 32 } }),
        light(#{ effect: false, configure_reporting: true, power_on_behavior: false, level_config: #{ features: ["on_transition_time", "off_transition_time", "on_level", "execute_if_off"] } }),
        numeric(#{ name: "ballast_minimum_level", cluster: "lightingBallastCfg", attribute: "minLevel", description: "Specifies the minimum light output of the ballast", access: "ALL", value_min: 1, value_max: 254, entity_category: "config" }),
        numeric(#{ name: "ballast_maximum_level", cluster: "lightingBallastCfg", attribute: "maxLevel", description: "Specifies the maximum light output of the ballast", access: "ALL", value_min: 1, value_max: 254, entity_category: "config" }),
        numeric(#{ name: "ballast_power_on_level", cluster: "lightingBallastCfg", attribute: "powerOnLevel", description: "Level applied after mains power returns; 255 restores the previous level", access: "ALL", value_min: 1, value_max: 255, entity_category: "config" }),
        identify(),
    ],
});
