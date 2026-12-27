// PushOk Hardware POK020 — Battery powered thermostat valve
// Port of the zigbee-herdsman-converters definition (src/devices/pushok.ts, "POK020").

const ALARMS = #{ "0": "ok", "1": "never_calibrated", "2": "calibration_error_p0", "3": "calibration_error_p1_not_found",
    "4": "calibration_error_p1_too_close", "5": "calibration_error_p2_too_small", "6": "calibration_error_p2_not_found",
    "7": "calibration_lost" };

fn write_thermostat(attribute, raw) {
    zcl::write("hvacThermostat", [[attribute, raw]])
}

// pushokExtend.pok020Thermostat
fn pok020_thermostat() {
    extend(#{
        exposes: [
            e::climate()
                .with_setpoint("occupied_heating_setpoint", -45, 60, 0.1, access::ALL)
                .with_setpoint("unoccupied_heating_setpoint", -45, 60, 0.1, access::ALL)
                .with_local_temperature(access::STATE_GET)
                .with_system_mode(["off", "heat"], access::ALL)
                .with_local_temperature_calibration(),
            e::enum_("sensor_source", access::ALL, ["internal", "external"]).with_description("Temperature sensor used for control"),
            e::enum_("alarm", access::STATE_GET, ["ok", "never_calibrated", "calibration_error_p0", "calibration_error_p1_not_found",
                "calibration_error_p1_too_close", "calibration_error_p2_too_small", "calibration_error_p2_not_found", "calibration_lost"])
                .with_description("Calibration status alarm"),
        ],
        from_zigbee: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let data = msg.data;
            let result = #{};
            if data.localTemp != () { result.local_temperature = data.localTemp / 100.0; }
            if data.occupiedHeatingSetpoint != () { result.occupied_heating_setpoint = data.occupiedHeatingSetpoint / 100.0; }
            if data.unoccupiedHeatingSetpoint != () { result.unoccupied_heating_setpoint = data.unoccupiedHeatingSetpoint / 100.0; }
            if data.systemMode != () {
                let raw = data.systemMode;
                result.system_mode = if raw == 0 { "off" } else if raw == 4 { "heat" } else { raw };
            }
            if data.localTemperatureCalibration != () {
                result.local_temperature_calibration = data.localTemperatureCalibration / 10.0;
            }
            if data.remoteSensing != () {
                let rs = data.remoteSensing;
                result.remote_sensing = rs;
                result.sensor_source = if (js_int(rs) & 0x01) != 0 { "external" } else { "internal" };
            }
            if data.alarmMask != () {
                let am = data.alarmMask;
                result.alarm_mask = am;
                let alarm = global::ALARMS[js_string(am)];
                result.alarm = if alarm == () { `unknown_${js_string(am)}` } else { alarm };
            }
            result
        } }],
        to_zigbee: [
            #{ key: ["occupied_heating_setpoint"], convert_set: |key, value, meta| {
                let temp = js_number(value);
                #{ actions: [write_thermostat("occupiedHeatingSetpoint", math_round(temp * 100))], state: #{ occupied_heating_setpoint: temp } }
            } },
            #{ key: ["unoccupied_heating_setpoint"], convert_set: |key, value, meta| {
                let temp = js_number(value);
                #{ actions: [write_thermostat("unoccupiedHeatingSetpoint", math_round(temp * 100))], state: #{ unoccupied_heating_setpoint: temp } }
            } },
            #{ key: ["system_mode"], convert_set: |key, value, meta| {
                let v = js_text(value);
                v.make_lower();
                let raw = if v == "off" { 0 } else if v == "heat" { 4 } else { throw `Unsupported system_mode: ${js_text(value)}` };
                #{ actions: [write_thermostat("systemMode", raw)], state: #{ system_mode: v } }
            } },
            #{ key: ["local_temperature_calibration"], convert_set: |key, value, meta| {
                let v = math_round(js_number(value) * 10) / 10.0;
                #{ actions: [write_thermostat("localTemperatureCalibration", math_round(v * 10))], state: #{ local_temperature_calibration: v } }
            } },
            #{ key: ["sensor_source"], convert_set: |key, value, meta| {
                let src = js_text(value);
                let current = meta.state.remote_sensing ?? 0;
                let new_mask = js_int(current) & -2; // & ~0x01
                if src == "external" { new_mask = new_mask | 0x01; }
                #{ actions: [write_thermostat("remoteSensing", new_mask)], state: #{ sensor_source: src, remote_sensing: new_mask } }
            } },
        ],
    })
}

device(#{
    zigbee_model: ["POK020"],
    model: "POK020",
    vendor: "PushOk Hardware",
    description: "Battery powered thermostat valve",
    ota: true,

    extend: [
        on_off(#{ power_on_behavior: false, configure_reporting: false }),
        battery(#{ percentage: true, voltage: true, low_status: false, percentage_reporting: false }),
        numeric(#{ name: "rod_zero_position", cluster: "genAnalogInput", attribute: "resolution", description: "Rod zero position", unit: "mm", access: "STATE_GET", precision: 1, reporting: false }),
        numeric(#{ name: "rod_length", cluster: "genAnalogInput", attribute: "presentValue", description: "Rod length", unit: "mm", access: "STATE_GET", precision: 1, reporting: false }),
        numeric(#{ name: "rod_position", cluster: "genAnalogOutput", attribute: "presentValue", description: "Rod position", unit: "%", access: "ALL", value_min: 0, value_max: 100, value_step: 0.5, precision: 1, reporting: false }),
        numeric(#{ name: "external_temperature", cluster: "genAnalogValue", attribute: "presentValue", description: "External temperature", unit: "°C", access: "ALL", value_min: -50, value_max: 120, value_step: 0.5, precision: 1, reporting: false }),
        enum_lookup(#{ name: "control_preset", lookup: [["conservative", 0], ["moderate", 1], ["aggressive", 2]], cluster: "genMultistateOutput", attribute: "presentValue", description: "Control steps preset", access: "ALL", reporting: false }),
        pok020_thermostat(),
    ],
});
