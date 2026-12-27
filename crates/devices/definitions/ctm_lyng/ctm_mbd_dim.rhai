// CTM Lyng CTM_MBD_Dim — MBD Dim, motion detector with dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/ctm.ts, "CTM_MBD_Dim").

import "local";

device(#{
    zigbee_model: ["MBD Dim"],
    model: "CTM_MBD_Dim",
    vendor: "CTM Lyng",
    description: "MBD Dim, motion detector with dimmer",
    disable_default_response: true,

    exposes: [
        e::light().with_brightness(),
        e::occupancy(),
        e::binary("device_enabled", access::ALL, "ON", "OFF").with_description("Turn the device on or off"),
        e::numeric("ballast_minimum_level", access::ALL).with_description("Specifies the minimum brightness value").with_value_min(10).with_value_max(97),
        e::numeric("ballast_maximum_level", access::ALL).with_description("Specifies the maximum brightness value").with_value_min(10).with_value_max(97),
        e::numeric("ballast_power_on_level", access::ALL).with_description("Specifies the initialisation light level. Can not be set lower than \"ballast_minimum_level\"").with_value_min(10).with_value_max(97),
    ],

    from_zigbee: [
        fz::occupancy(),
        local::fz_device_enabled("onOff"),
        local::fz_relay_state(),
        fz::brightness(),
        fz::lighting_ballast_configuration(),
    ],
    to_zigbee: [
        local::tz_mbd_device_enabled(),
        local::tz_relay_state(),
        // tzLocal.ctm_mbd_brightness
        #{ key: ["brightness"],
           convert_set: |key, value, meta| #{ actions: [zcl::command("genLevelCtrl", "moveToLevel", #{ level: value, transtime: 1, optionsMask: 0, optionsOverride: 0 })] },
           convert_get: |key, meta| [zcl::read("genLevelCtrl", ["currentLevel"])] },
        tz::ballast_config(),
    ],

    extend: [
        custom_cluster("genOnOff", 6, #{ "deviceMode": #{ id: 8704, type: 32 }, "deviceEnabled": #{ id: 8705, type: 16 }, "childLock": #{ id: 8706, type: 16 }, "currentFlag": #{ id: 20480, type: 32, manufacturer_code: 4919 }, "relayState": #{ id: 20481, type: 16, manufacturer_code: 4919 } }),
        illuminance(),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("lightingBallastCfg", #{ endpoint: 1 }),
        zcl::bind("msOccupancySensing", #{ endpoint: 1 }),
        zcl::read("genOnOff", ["onOff"], #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        zcl::read("genLevelCtrl", ["currentLevel"], #{ endpoint: 1 }),
        reporting::brightness(#{ endpoint: 1 }),
        zcl::read("lightingBallastCfg", ["minLevel", "maxLevel", "powerOnLevel"], #{ endpoint: 1 }),
        zcl::report("lightingBallastCfg", "minLevel", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("lightingBallastCfg", "maxLevel", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("lightingBallastCfg", "powerOnLevel", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("msOccupancySensing", ["occupancy"], #{ endpoint: 1 }),
        reporting::occupancy(#{ endpoint: 1 }),
        zcl::read("genOnOff", ["relayState"], #{ manufacturer_code: 4919, endpoint: 1 }),
        zcl::report("genOnOff", "relayState", 1, 3600, 0, #{ manufacturer_code: 0x1337, endpoint: 1 }),
    ],
});
