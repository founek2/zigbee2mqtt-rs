// Code shared by the Wiser thermostats (herdsman's src/devices/schneider_electric.ts). Scripts use
// it with `import "thermostat";` as `thermostat::custom_cluster()`.

// Zcl.ManufacturerCode.SCHNEIDER_ELECTRIC
const SCHNEIDER = 0x105e;

const ZONE_MODES = [["manual", 1], ["schedule", 2], ["energy_saver", 3], ["holiday", 6]];

// schneiderElectricExtend.customThermostatCluster()
fn custom_thermostat_cluster() {
    custom_cluster("hvacThermostat", 513, #{ "schneiderWiserSpecific": #{ id: 57616, type: 48, manufacturer_code: 4190, write: true, max: 255 }, "controlStatus": #{ id: 57873, type: 48, manufacturer_code: 4190 }, "localTemperatureSourceSelect": #{ id: 57874, type: 32, manufacturer_code: 4190, write: true, max: 254 }, "controlType": #{ id: 57875, type: 48, manufacturer_code: 4190, write: true }, "thermostatApplication": #{ id: 57878, type: 48, manufacturer_code: 4190, write: true }, "heatingFuel": #{ id: 57879, type: 48, manufacturer_code: 4190, write: true }, "heatTransferMedium": #{ id: 57880, type: 48, manufacturer_code: 4190, write: true }, "heatingEmitter": #{ id: 57882, type: 48, manufacturer_code: 4190, write: true }, "wiserSmartZoneMode": #{ id: 57360, type: 48, manufacturer_code: 4190, write: true }, "wiserSmartHactConfig": #{ id: 57361, type: 24, manufacturer_code: 4190, write: true }, "wiserSmartOpenWindowDetectionStatus": #{ id: 57362, type: 32, manufacturer_code: 4190 }, "wiserSmartCurrentFilPiloteMode": #{ id: 57376, type: 48, manufacturer_code: 4190, write: true }, "wiserSmartValvePosition": #{ id: 57392, type: 32, manufacturer_code: 4190 }, "wiserSmartValveCalibrationStatus": #{ id: 57393, type: 48, manufacturer_code: 4190 } }, #{ commands: #{ "schneiderWiserThermostatBoost": #{ id: 128, parameters: [#{ "name": "command", "type": 48, "max": 255 }, #{ "name": "enable", "type": 48, "max": 255 }, #{ "name": "temperature", "type": 33, "max": 65535 }, #{ "name": "duration", "type": 33, "max": 65535 }] }, "wiserSmartSetSetpoint": #{ id: 224, parameters: [#{ "name": "operatingmode", "type": 32, "max": 255 }, #{ "name": "zonemode", "type": 32, "max": 255 }, #{ "name": "setpoint", "type": 41, "min": -32768, "max": 32767 }, #{ "name": "reserved", "type": 32, "max": 255 }] }, "wiserSmartSetFipMode": #{ id: 225, parameters: [#{ "name": "zonemode", "type": 32, "max": 255 }, #{ "name": "fipmode", "type": 48, "max": 255 }, #{ "name": "reserved", "type": 32, "max": 255 }] }, "wiserSmartCalibrateValve": #{ id: 226, parameters: [] } } })
}

// schneiderElectricExtend.runningStateFromPower()
fn running_state_from_power() {
    extend(#{
        from_zigbee: [#{ cluster: "seMetering", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                if "instantaneousDemand" in msg.data {
                    #{ running_state: if js_number(msg.data.instantaneousDemand) > 0 { "heat" } else { "idle" } }
                }
            } }],
    })
}

// schneiderElectricExtend.fixedLoadDemand(): a load of 0 W, which keeps the thermostat from
// reporting its running state, becomes 1 W at configure
fn fixed_load_demand() {
    [
        numeric(#{ name: "fixed_load_demand", cluster: "seMetering", attribute: "fixedLoadDemand",
            description: "Load in W when heating is on (between 1-3600 W). The thermostat reports this value as power (instantaneousDemand) when heating is on. The load has to be defined if the device should report running state ('heat' or 'idle').",
            entity_category: "config", unit: "W", value_min: 0, value_max: 3600, value_step: 1, manufacturer_code: global::SCHNEIDER }),
        extend(#{ configure: [zcl::computed(|meta| {
            for ep in meta.device.endpoints {
                if 0x0702 in ep.input_clusters {
                    let options = #{ manufacturer_code: 0x105e, endpoint: ep.id };
                    return zcl::read_then(zcl::read("seMetering", ["fixedLoadDemand"], options), |values, meta| {
                        if values.fixedLoadDemand != 0 { return []; }
                        [zcl::write("seMetering", [["fixedLoadDemand", 1]], options)]
                    });
                }
            }
            throw `Device ${meta.device.ieee_address} has no input cluster seMetering`;
        })] }),
    ]
}

// fzLocal.cctfr6400_ignore_thermostat_read: the display's poll reads, answered from the attribute
// cache, reach the converters too; this one takes them without a "No converter available" line
fn fz_ignore_thermostat_read() {
    #{ cluster: "hvacThermostat", types: ["read"], convert: |msg, meta| () }
}

// fzLocal.schneider_temperature
fn fz_temperature() {
    #{ cluster: "msTemperatureMeasurement", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let value = msg.data.measuredValue;
           let result = #{};
           result[postfix_with_endpoint_name("local_temperature", msg, meta)] = if value == () { () } else { value / 100.0 };
           result
       } }
}

// A setpoint in °C as the attribute cache has it: rounded to 0.5 °C
fn cached_setpoint(value) {
    (js_number(to_fixed(math_round(js_number(to_fixed(value * 2, 1))) / 2.0, 1)) * 100).to_int()
}

// tzLocal.wiser_sed_zone_mode: the mode is only cached, the thermostat reads it when it wakes up
fn set_zone_mode(value) {
    let mode = get_from_lookup(value, global::ZONE_MODES);
    #{ actions: [zcl::save_attributes("hvacThermostat", #{ wiserSmartZoneMode: mode })], state: #{ zone_mode: value } }
}

// tzLocal.wiser_sed_occupied_heating_setpoint and cctfr6400_thermostat_occupied_heating_setpoint
fn set_occupied_heating_setpoint(value) {
    assert_number(value, "occupied_heating_setpoint");
    #{ actions: [zcl::save_attributes("hvacThermostat", #{ occupiedHeatingSetpoint: cached_setpoint(value) })],
       state: #{ occupied_heating_setpoint: value } }
}

// fzLocal.wiser_smart_setpoint_command_client: the setpoint changed on the device is what its next
// read gets
fn wiser_smart_setpoint_command() {
    extend(#{
        from_zigbee: [#{ cluster: "hvacThermostat", types: ["commandWiserSmartSetSetpoint"],
            convert: |msg, meta| #{ occupied_heating_setpoint: msg.data.setpoint / 100.0 } }],
        responders: [#{ cluster: "hvacThermostat", types: ["commandWiserSmartSetSetpoint"],
            respond: |msg, meta| [zcl::save_attributes("hvacThermostat", #{ occupiedHeatingSetpoint: msg.data.setpoint }, #{ endpoint: msg.endpoint })] }],
    })
}

// `state` with the name of an attribute's value; as it is for an unknown value
fn with_name(state, property, value, names) {
    for name in names {
        if name[0] == value { state[property] = name[1]; }
    }
    state
}

// fzLocal.wiser_smart_thermostat: fz.thermostat and the Wiser attributes. herdsman publishes the
// state itself, also an empty one
fn wiser_smart_thermostat_state(data, msg, meta) {
    let result = fz::thermostat().convert(msg, meta);
    if result == () { result = #{}; }
    if "wiserSmartOpenWindowDetectionStatus" in data {
        result.window_open = data.wiserSmartOpenWindowDetectionStatus == 1;
    }
    result = with_name(result, "zone_mode", data.wiserSmartZoneMode, [[1, "manual"], [2, "schedule"], [3, "energy_saver"], [6, "holiday"]]);
    result = with_name(result, "hact_config", data.wiserSmartHactConfig, [[0, "unconfigured"], [128, "setpoint_switch"], [130, "setpoint_fip"], [131, "fip_fip"]]);
    result = with_name(result, "fip_setting", data.wiserSmartCurrentFilPiloteMode,
        [[0, "comfort"], [1, "comfort_-1"], [2, "comfort_-2"], [3, "energy_saving"], [4, "frost_protection"], [5, "off"]]);
    // Values above 100 are raw calibration codes
    if "wiserSmartValvePosition" in data && data.wiserSmartValvePosition <= 100 {
        result.pi_heating_demand = data.wiserSmartValvePosition;
    }
    if "wiserSmartValveCalibrationStatus" in data {
        result = with_name(result, "valve_calibration_status", data.wiserSmartValveCalibrationStatus,
            [[0, "ongoing"], [1, "successful"], [2, "uncalibrated"], [3, "failed_e1"], [4, "failed_e2"], [5, "failed_e3"]]);
        result.calibrate_valve = "idle";
    }
    result
}

// Default values of the attributes the device reads, and the binds to the coordinator's endpoint
// 11, which the device needs "due to some hardcoding"
fn configure_wiser(clusters) {
    [
        zcl::save_attributes("hvacThermostat", #{ minHeatSetpointLimit: 700, maxHeatSetpointLimit: 3000, occupiedHeatingSetpoint: 2000, systemMode: 4 }, #{ endpoint: 11 }),
        zcl::computed(|meta| clusters.map(|c| zcl::bind(c, #{ endpoint: 11, target: meta.coordinator, target_endpoint: 11 }))),
    ]
}
