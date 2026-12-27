// Danfoss Icon2 — Icon2 Main Controller, Room Thermostat or Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/danfoss.ts, "Icon2").

import "local";

fn exposes() {
    let features = [];
    for i in 1..=15 {
        let ep = i.to_string();
        features += [e::battery().with_endpoint(ep), local::climate(ep)] + local::room_limits(ep) + [
            e::enum_("schedule_type_used", access::STATE_GET, ["regular_schedule_selected", "vacation_schedule_selected"]).with_endpoint(ep).with_description("Danfoss schedule mode"),
            e::enum_("icon2_pre_heat", access::STATE_GET, ["disable", "enable"]).with_endpoint(ep).with_description("Danfoss pre heat control"),
            e::enum_("icon2_pre_heat_status", access::STATE_GET, ["disable", "enable"]).with_endpoint(ep).with_description("Danfoss pre heat status"),
            local::floor_temperature(ep),
            e::numeric("humidity", access::STATE_GET).with_unit("%").with_endpoint(ep).with_description("Humidity"),
        ];
    }
    features + [
        local::system_status("232"),
        e::enum_("heat_supply_request", access::STATE_GET, ["none", "heat_supply_request"]).with_endpoint("232").with_description("Danfoss heat supply request"),
    ] + local::controller("232") + [
        e::enum_("icon_forced_heating_cooling", access::STATE_GET, ["force_heating", "force_cooling", "none"]).with_endpoint("232").with_description("Main Controller application"),
    ]
}

device(#{
    fingerprint: [
        #{ model_id: "0x0210", manufacturer_name: "Danfoss" },
        #{ model_id: "0x0211", manufacturer_name: "Danfoss" },
        #{ model_id: "0x8040", manufacturer_name: "Danfoss" },
        #{ model_id: "0x8041", manufacturer_name: "Danfoss" },
        #{ model_id: "0x0042", manufacturer_name: "Danfoss" },
    ],
    model: "Icon2",
    vendor: "Danfoss",
    description: "Icon2 Main Controller, Room Thermostat or Sensor",
    ota: true,
    multi_endpoint: true,

    exposes: exposes(),

    from_zigbee: [
        local::fz_icon_battery(),
        fz::thermostat(#{ dont_map_pi_heating_demand: true }),
        local::fz_room(),
        local::fz_viewing_direction(),
        local::fz_floor_sensor(),
        // fzLocal.danfoss_icon_hvac_user_interface
        local::fz_enums("hvacUserInterfaceCfg", [
            ["keypadLockout", "keypad_lockout", #{ "0": "unlock", "1": "lock1", "2": "lock2", "3": "lock3", "4": "lock4", "5": "lock5" }],
            ["tempDisplayMode", "temperature_display_mode", #{ "0": "celsius", "1": "fahrenheit" }],
        ]),
        fz::temperature(),
        fz::humidity(),
        local::fz_regulator(),
    ],
    to_zigbee: [
        tz::thermostat_local_temperature(),
        tz::thermostat_occupied_heating_setpoint(),
        tz::thermostat_min_heat_setpoint_limit(),
        tz::thermostat_max_heat_setpoint_limit(),
        tz::thermostat_system_mode(),
    ] + local::tz_room() + [
        local::tz_read("schedule_type_used", "hvacThermostat", "danfossScheduleTypeUsed"),
        local::tz_read("icon2_pre_heat", "hvacThermostat", "danfossIcon2PreHeat"),
        local::tz_read("icon2_pre_heat_status", "hvacThermostat", "danfossIcon2PreHeatStatus"),
        tz::thermostat_keypad_lockout(),
        tz::temperature(),
        tz::humidity(),
        local::tz_read("system_status_code", "haDiagnostic", "danfossSystemStatusCode"),
        local::tz_read("heat_supply_request", "haDiagnostic", "danfossHeatSupplyRequest"),
        local::tz_read("system_status_water", "haDiagnostic", "danfossSystemStatusWater"),
        local::tz_read("multimaster_role", "haDiagnostic", "danfossMultimasterRole"),
        local::tz_read("icon_application", "haDiagnostic", "danfossIconApplication"),
        local::tz_read("icon_forced_heating_cooling", "haDiagnostic", "danfossIconForcedHeatingCooling"),
    ],

    extend: [
        custom_cluster("hvacThermostat", 513, #{ "danfossWindowOpenInternal": #{ id: 16384, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossWindowOpenExternal": #{ id: 16387, type: 16, manufacturer_code: 4678, write: true }, "danfossDayOfWeek": #{ id: 16400, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossTriggerTime": #{ id: 16401, type: 33, manufacturer_code: 4678, write: true, max: 65535 }, "danfossMountedModeActive": #{ id: 16402, type: 16, manufacturer_code: 4678, write: true }, "danfossMountedModeControl": #{ id: 16403, type: 16, manufacturer_code: 4678, write: true }, "danfossThermostatOrientation": #{ id: 16404, type: 16, manufacturer_code: 4678, write: true }, "danfossExternalMeasuredRoomSensor": #{ id: 16405, type: 41, manufacturer_code: 4678, write: true, min: -32768, max: 32767 }, "danfossRadiatorCovered": #{ id: 16406, type: 16, manufacturer_code: 4678, write: true }, "danfossAlgorithmScaleFactor": #{ id: 16416, type: 32, manufacturer_code: 4678, write: true, max: 255 }, "danfossHeatAvailable": #{ id: 16432, type: 16, manufacturer_code: 4678, write: true }, "danfossHeatRequired": #{ id: 16433, type: 16, manufacturer_code: 4678, write: true }, "danfossLoadBalancingEnable": #{ id: 16434, type: 16, manufacturer_code: 4678, write: true }, "danfossLoadRoomMean": #{ id: 16448, type: 41, manufacturer_code: 4678, write: true, min: -32768, max: 32767 }, "danfossLoadEstimate": #{ id: 16458, type: 41, manufacturer_code: 4678, write: true, min: -32768, max: 32767 }, "danfossRegulationSetpointOffset": #{ id: 16459, type: 40, manufacturer_code: 4678, write: true, min: -128, max: 127 }, "danfossAdaptionRunControl": #{ id: 16460, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossAdaptionRunStatus": #{ id: 16461, type: 24, manufacturer_code: 4678, write: true }, "danfossAdaptionRunSettings": #{ id: 16462, type: 24, manufacturer_code: 4678, write: true }, "danfossPreheatStatus": #{ id: 16463, type: 16, manufacturer_code: 4678, write: true }, "danfossPreheatTime": #{ id: 16464, type: 35, manufacturer_code: 4678, write: true }, "danfossWindowOpenFeatureEnable": #{ id: 16465, type: 16, manufacturer_code: 4678, write: true }, "danfossHeatingSystemMode": #{ id: 16473, type: 32, manufacturer_code: 4678, write: true, max: 255 }, "danfossRoomStatusCode": #{ id: 16640, type: 25, manufacturer_code: 4678, write: true }, "danfossOutputStatus": #{ id: 16656, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossRoomFloorSensorMode": #{ id: 16672, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossFloorMinSetpoint": #{ id: 16673, type: 41, manufacturer_code: 4678, write: true, min: -32768, max: 32767 }, "danfossFloorMaxSetpoint": #{ id: 16674, type: 41, manufacturer_code: 4678, write: true, min: -32768, max: 32767 }, "danfossScheduleTypeUsed": #{ id: 16688, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossIcon2PreHeat": #{ id: 16689, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossIcon2PreHeatStatus": #{ id: 16719, type: 48, manufacturer_code: 4678, write: true, max: 255 } }, #{ commands: #{ "danfossSetpointCommand": #{ id: 64, parameters: [#{ "name": "setpointType", "type": 48, "max": 255 }, #{ "name": "setpoint", "type": 41, "min": -32768, "max": 32767 }] }, "danfossPreHeatCommand": #{ id: 66, parameters: [#{ "name": "type", "type": 48, "max": 255 }, #{ "name": "timestamp", "type": 35 }] } } }),
        custom_cluster("haDiagnostic", 2821, #{ "danfossSystemStatusCode": #{ id: 16384, type: 25, manufacturer_code: 4678, write: true }, "danfossHeatSupplyRequest": #{ id: 16433, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossSystemStatusWater": #{ id: 16896, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossMultimasterRole": #{ id: 16897, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossIconApplication": #{ id: 16912, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossIconForcedHeatingCooling": #{ id: 16928, type: 48, manufacturer_code: 4678, write: true, max: 255 } }),
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4], ["5", 5], ["6", 6], ["7", 7], ["8", 8], ["9", 9], ["10", 10], ["11", 11], ["12", 12], ["13", 13], ["14", 14], ["15", 15], ["232", 232]] }),
    ],

    configure: [
        zcl::for_endpoints([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15], [
            zcl::bind("genPowerCfg"),
            zcl::bind("hvacThermostat"),
            zcl::bind("hvacUserInterfaceCfg"),
            zcl::bind("msTemperatureMeasurement"),
            zcl::bind("msRelativeHumidity"),
            reporting::battery_percentage_remaining(),
            reporting::thermostat_temperature(),
            reporting::thermostat_occupied_heating_setpoint(),
            zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 10),
            reporting::humidity(),
            zcl::read("genPowerCfg", ["batteryPercentageRemaining"]),
            zcl::read("hvacThermostat", ["localTemp", "occupiedHeatingSetpoint", "minHeatSetpointLimit", "maxHeatSetpointLimit", "systemMode"]),
            zcl::read("hvacThermostat", ["danfossRoomFloorSensorMode", "danfossFloorMinSetpoint", "danfossFloorMaxSetpoint"], #{ manufacturer_code: 0x1246 }),
            zcl::read("hvacUserInterfaceCfg", ["keypadLockout"]),
            zcl::read("msTemperatureMeasurement", ["measuredValue"]),
            zcl::read("msRelativeHumidity", ["measuredValue"]),
            // a room of the main controller (which has endpoint 232), or a single thermostat
            zcl::if_device(#{ endpoint: [232] }, [
                zcl::report("hvacThermostat", "danfossOutputStatus", 0, 3600, 1, #{ manufacturer_code: 0x1246 }),
                zcl::read("hvacThermostat", ["setpointChangeSource"]),
                zcl::read("hvacThermostat", ["danfossRoomStatusCode", "danfossOutputStatus"], #{ manufacturer_code: 0x1246 }),
            ], [
                zcl::read("genBasic", ["modelId", "powerSource"]),
            ]),
        ]),
        zcl::for_endpoints([232], [
            zcl::bind("genBasic"),
            zcl::bind("haDiagnostic"),
            zcl::read("genBasic", ["modelId", "powerSource", "appVersion", "stackVersion", "hwVersion", "dateCode"]),
            zcl::read("haDiagnostic", ["danfossSystemStatusCode", "danfossHeatSupplyRequest", "danfossSystemStatusWater", "danfossMultimasterRole", "danfossIconApplication", "danfossIconForcedHeatingCooling"], #{ manufacturer_code: 0x1246 }),
        ]),
    ],
});
