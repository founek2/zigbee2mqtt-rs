// Danfoss Icon — Icon Main Controller with Zigbee Module, Room Thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/danfoss.ts, "Icon").

import "local";

fn room_exposes(ep) {
    [
        e::battery().with_endpoint(ep),
        local::climate(ep),
        e::numeric("abs_min_heat_setpoint_limit", access::STATE).with_unit("°C").with_endpoint(ep).with_description("Absolute min temperature allowed on the device"),
        e::numeric("abs_max_heat_setpoint_limit", access::STATE).with_unit("°C").with_endpoint(ep).with_description("Absolute max temperature allowed on the device"),
    ] + local::room_limits(ep) + [local::floor_temperature(ep)]
}

device(#{
    fingerprint: [
        #{ model_id: "0x0200", manufacturer_name: "Danfoss" },
        #{ model_id: "0x8020", manufacturer_name: "Danfoss" },
        #{ model_id: "0x8021", manufacturer_name: "Danfoss" },
        #{ model_id: "0x8030", manufacturer_name: "Danfoss" },
        #{ model_id: "0x8031", manufacturer_name: "Danfoss" },
        #{ model_id: "0x8034", manufacturer_name: "Danfoss" },
        #{ model_id: "0x8035", manufacturer_name: "Danfoss" },
    ],
    model: "Icon",
    vendor: "Danfoss",
    description: "Icon Main Controller with Zigbee Module, Room Thermostat",
    endpoints: #{ l1: 1, l2: 2, l3: 3, l4: 4, l5: 5, l6: 6, l7: 7, l8: 8, l9: 9, l10: 10, l11: 11, l12: 12, l13: 13, l14: 14, l15: 15, l16: 232 },
    multi_endpoint: true,

    // Only the rooms of the controller with an endpoint (a wired room); all of them for the dummy
    // device and a device without known endpoints
    exposes: |device, options| {
        let ids = if device.endpoints == () { [] } else { device.endpoints.map(|ep| ep.id) };
        let features = [];
        for i in 1..=15 {
            if ids.is_empty() || i in ids { features += room_exposes(`l${i}`); }
        }
        if ids.is_empty() || 232 in ids { features += [local::system_status("l16")] + local::controller("l16"); }
        features
    },

    from_zigbee: [
        local::fz_icon_battery(),
        fz::thermostat(#{ dont_map_pi_heating_demand: true }),
        local::fz_room(),
        local::fz_viewing_direction(),
        local::fz_regulator(),
        local::fz_floor_sensor(),
        fz::temperature(),
    ],
    to_zigbee: [
        tz::thermostat_local_temperature(),
        tz::thermostat_occupied_heating_setpoint(),
        tz::thermostat_min_heat_setpoint_limit(),
        tz::thermostat_max_heat_setpoint_limit(),
        tz::thermostat_system_mode(),
    ] + local::tz_room() + [
        tz::temperature(),
        local::tz_read("system_status_code", "haDiagnostic", "danfossSystemStatusCode"),
        local::tz_read("system_status_water", "haDiagnostic", "danfossSystemStatusWater"),
        local::tz_read("multimaster_role", "haDiagnostic", "danfossMultimasterRole"),
        local::tz_read("icon_application", "haDiagnostic", "danfossIconApplication"),
    ],

    extend: [
        custom_cluster("hvacThermostat", 513, #{ "danfossWindowOpenInternal": #{ id: 16384, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossWindowOpenExternal": #{ id: 16387, type: 16, manufacturer_code: 4678, write: true }, "danfossDayOfWeek": #{ id: 16400, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossTriggerTime": #{ id: 16401, type: 33, manufacturer_code: 4678, write: true, max: 65535 }, "danfossMountedModeActive": #{ id: 16402, type: 16, manufacturer_code: 4678, write: true }, "danfossMountedModeControl": #{ id: 16403, type: 16, manufacturer_code: 4678, write: true }, "danfossThermostatOrientation": #{ id: 16404, type: 16, manufacturer_code: 4678, write: true }, "danfossExternalMeasuredRoomSensor": #{ id: 16405, type: 41, manufacturer_code: 4678, write: true, min: -32768, max: 32767 }, "danfossRadiatorCovered": #{ id: 16406, type: 16, manufacturer_code: 4678, write: true }, "danfossAlgorithmScaleFactor": #{ id: 16416, type: 32, manufacturer_code: 4678, write: true, max: 255 }, "danfossHeatAvailable": #{ id: 16432, type: 16, manufacturer_code: 4678, write: true }, "danfossHeatRequired": #{ id: 16433, type: 16, manufacturer_code: 4678, write: true }, "danfossLoadBalancingEnable": #{ id: 16434, type: 16, manufacturer_code: 4678, write: true }, "danfossLoadRoomMean": #{ id: 16448, type: 41, manufacturer_code: 4678, write: true, min: -32768, max: 32767 }, "danfossLoadEstimate": #{ id: 16458, type: 41, manufacturer_code: 4678, write: true, min: -32768, max: 32767 }, "danfossRegulationSetpointOffset": #{ id: 16459, type: 40, manufacturer_code: 4678, write: true, min: -128, max: 127 }, "danfossAdaptionRunControl": #{ id: 16460, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossAdaptionRunStatus": #{ id: 16461, type: 24, manufacturer_code: 4678, write: true }, "danfossAdaptionRunSettings": #{ id: 16462, type: 24, manufacturer_code: 4678, write: true }, "danfossPreheatStatus": #{ id: 16463, type: 16, manufacturer_code: 4678, write: true }, "danfossPreheatTime": #{ id: 16464, type: 35, manufacturer_code: 4678, write: true }, "danfossWindowOpenFeatureEnable": #{ id: 16465, type: 16, manufacturer_code: 4678, write: true }, "danfossHeatingSystemMode": #{ id: 16473, type: 32, manufacturer_code: 4678, write: true, max: 255 }, "danfossRoomStatusCode": #{ id: 16640, type: 25, manufacturer_code: 4678, write: true }, "danfossOutputStatus": #{ id: 16656, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossRoomFloorSensorMode": #{ id: 16672, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossFloorMinSetpoint": #{ id: 16673, type: 41, manufacturer_code: 4678, write: true, min: -32768, max: 32767 }, "danfossFloorMaxSetpoint": #{ id: 16674, type: 41, manufacturer_code: 4678, write: true, min: -32768, max: 32767 }, "danfossScheduleTypeUsed": #{ id: 16688, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossIcon2PreHeat": #{ id: 16689, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossIcon2PreHeatStatus": #{ id: 16719, type: 48, manufacturer_code: 4678, write: true, max: 255 } }, #{ commands: #{ "danfossSetpointCommand": #{ id: 64, parameters: [#{ "name": "setpointType", "type": 48, "max": 255 }, #{ "name": "setpoint", "type": 41, "min": -32768, "max": 32767 }] }, "danfossPreHeatCommand": #{ id: 66, parameters: [#{ "name": "type", "type": 48, "max": 255 }, #{ "name": "timestamp", "type": 35 }] } } }),
        custom_cluster("haDiagnostic", 2821, #{ "danfossSystemStatusCode": #{ id: 16384, type: 25, manufacturer_code: 4678, write: true }, "danfossHeatSupplyRequest": #{ id: 16433, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossSystemStatusWater": #{ id: 16896, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossMultimasterRole": #{ id: 16897, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossIconApplication": #{ id: 16912, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossIconForcedHeatingCooling": #{ id: 16928, type: 48, manufacturer_code: 4678, write: true, max: 255 } }),
    ],

    configure: [
        zcl::for_endpoints([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15], [
            zcl::bind("genPowerCfg"),
            zcl::bind("hvacThermostat"),
            reporting::battery_percentage_remaining(),
            reporting::thermostat_temperature(),
            reporting::thermostat_occupied_heating_setpoint(),
            zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 10),
            zcl::report("hvacThermostat", "danfossOutputStatus", 0, 3600, 1, #{ manufacturer_code: 0x1246 }),
            zcl::read("genPowerCfg", ["batteryPercentageRemaining"]),
            zcl::read("hvacThermostat", ["localTemp", "occupiedHeatingSetpoint", "setpointChangeSource", "absMinHeatSetpointLimit", "absMaxHeatSetpointLimit", "minHeatSetpointLimit", "maxHeatSetpointLimit", "systemMode"]),
            zcl::read("hvacThermostat", ["danfossRoomStatusCode", "danfossOutputStatus", "danfossRoomFloorSensorMode", "danfossFloorMinSetpoint", "danfossFloorMaxSetpoint"], #{ manufacturer_code: 0x1246 }),
        ]),
        // the main controller
        zcl::bind("haDiagnostic", #{ endpoint: 232 }),
        zcl::read("haDiagnostic", ["danfossSystemStatusCode", "danfossSystemStatusWater", "danfossMultimasterRole"], #{ manufacturer_code: 0x1246, endpoint: 232 }),
        // read on its own: firmware of 0x80xx models may not support it
        zcl::read("haDiagnostic", ["danfossIconApplication"], #{ manufacturer_code: 0x1246, endpoint: 232 }),
    ],
});
