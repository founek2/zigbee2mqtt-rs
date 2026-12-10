// Modern extends local to herdsman's src/devices/elko.ts. Scripts use them with
// `import "local";` as `local::elko_thermostat(#{..})`.

// elkoExtend.elkoThermostat: m.thermostat, its climate expose with ELKO's system mode, running
// state and calibration added after the setpoint, the calculated power, and converters for
// ELKO's hvacThermostat attributes (air / floor sensor, power status, relay, calibration). Only
// the heating setpoint is supported. (Named apart from `thermostat`, which it calls.)
fn elko_thermostat(args) {
    let setpoints = args.setpoints.values;
    if setpoints.keys() != ["occupiedHeatingSetpoint"] {
        throw "elko_thermostat: only setpoints.values.occupiedHeatingSetpoint is supported";
    }
    let s = setpoints.occupiedHeatingSetpoint;
    [
        without_exposes(thermostat(args)),
        extend(#{
            exposes: [
                e::climate()
                    .with_local_temperature()
                    .with_setpoint("occupied_heating_setpoint", s.min, s.max, s.step)
                    .with_system_mode(["off", "heat"])
                    .with_running_state(["idle", "heat"])
                    .with_local_temperature_calibration(),
                e::numeric("power", access::STATE).with_unit("W").with_description("Calculated power usage (load * relay state)"),
            ],
            from_zigbee: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
                let result = #{};
                if "localTemp" in msg.data || "elkoExternalTemp" in msg.data {
                    let sensor_mode = meta.state.sensor;
                    if !js_truthy(sensor_mode) {
                        sensor_mode = "air";
                    }
                    let air = if "localTemp" in msg.data { precision_round(msg.data.localTemp, 2) / 100.0 } else { () };
                    let floor = if "elkoExternalTemp" in msg.data { precision_round(msg.data.elkoExternalTemp, 2) / 100.0 } else { () };
                    if air != () {
                        result.air_temp = air;
                    }
                    if floor != () {
                        result.floor_temp = floor;
                    }
                    let display = if sensor_mode == "floor" || sensor_mode == "supervisor_floor" {
                        if floor != () { floor } else { meta.state.floor_temp }
                    } else {
                        if air != () { air } else { meta.state.air_temp }
                    };
                    if display != () && display >= -273.15 {
                        result.local_temperature = precision_round(display, 2);
                    }
                }
                if "elkoLoad" in msg.data {
                    result.load = msg.data.elkoLoad;
                }
                if "elkoPowerStatus" in msg.data {
                    result.system_mode = if js_truthy(msg.data.elkoPowerStatus) { "heat" } else { "off" };
                }
                if "elkoRelayState" in msg.data {
                    result.running_state = if js_truthy(msg.data.elkoRelayState) { "heat" } else { "idle" };
                }
                if "elkoCalibration" in msg.data {
                    result.local_temperature_calibration = math_round(msg.data.elkoCalibration / 10.0);
                }
                let running_state = if js_truthy(result.running_state) { result.running_state } else { meta.state.running_state };
                let load = if "load" in result { result.load } else { meta.state.load };
                if running_state != () && load != () {
                    result.power = if running_state == "heat" { load } else { 0 };
                }
                result
            } }],
            to_zigbee: [#{ key: ["system_mode", "local_temperature_calibration"], convert_set: |key, value, meta| {
                if key == "system_mode" {
                    let status = if value == "heat" { 1 } else { 0 };
                    return #{ actions: [zcl::write("hvacThermostat", "elkoPowerStatus", "boolean", status)], state: #{ system_mode: value } };
                }
                let calibration = math_round(js_number(value) * 10.0);
                #{ actions: [zcl::write("hvacThermostat", "elkoCalibration", "int16", calibration)], state: #{ local_temperature_calibration: value } }
            } }],
        }),
    ]
}
