// Sber (SDevices) code shared by the SBDV-00196 … SBDV-00205 scripts: the custom clusters and
// `sdevicesExtend` of zigbee-herdsman-converters' src/devices/sber.ts. The legacy
// `sdevices.fz` / `sdevices.tz` converters are in legacy.rhai.

// Zcl.ManufacturerCode.SBERDEVICES_LTD
export const MANUFACTURER_CODE = 0x152f;

// The thermostat's days, by bit (constants.thermostatDayOfWeek)
const DAYS = ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "away_or_vacation"];

// ---- custom clusters (sdevicesExtend.*Cluster) ----

fn sdevices_cluster() {
    custom_cluster("manuSpecificSDevices", 0xfccf, #{
        "buttonEnableMultiClick": #{ id: 4098, type: 16, write: true },
        "childLock": #{ id: 4099, type: 16, write: true },
        "ledIndicatorOnEnable": #{ id: 8193, type: 16, write: true },
        "ledIndicatorOnH": #{ id: 8194, type: 33, write: true, max: 65535 },
        "ledIndicatorOnS": #{ id: 8195, type: 32, write: true, max: 255 },
        "ledIndicatorOnB": #{ id: 8196, type: 32, write: true, max: 255 },
        "ledIndicatorOffEnable": #{ id: 8197, type: 16, write: true },
        "ledIndicatorOffH": #{ id: 8198, type: 33, write: true, max: 65535 },
        "ledIndicatorOffS": #{ id: 8199, type: 32, write: true, max: 255 },
        "ledIndicatorOffB": #{ id: 8200, type: 32, write: true, max: 255 },
        "ledIndicationType": #{ id: 8201, type: 48, write: true, max: 255 },
        "emergencyShutoffState": #{ id: 12289, type: 25 },
        "emergencyShutoffRecovery": #{ id: 12290, type: 25, write: true, max: 65535 },
        "upperVoltageThreshold": #{ id: 12305, type: 35, write: true, max: 4294967295 },
        "lowerVoltageThreshold": #{ id: 12306, type: 35, write: true, max: 4294967295 },
        "upperCurrentThreshold": #{ id: 12307, type: 35, write: true, max: 4294967295 },
        "upperTempThreshold": #{ id: 12308, type: 41, write: true, min: -32768 },
        "rmsVoltageMv": #{ id: 16385, type: 35 },
        "rmsCurrentMa": #{ id: 16386, type: 35 },
        "activePowerMw": #{ id: 16387, type: 43 },
        "powerProfile": #{ id: 16640, type: 48, write: true, max: 255 },
        "neutralPresence": #{ id: 16641, type: 48, write: true, max: 255 },
        "rtcStatus": #{ id: 20481, type: 25 },
    }, #{ manufacturer_code: global::MANUFACTURER_CODE })
}

fn ha_diagnostic_cluster() {
    custom_cluster("haDiagnostic", 0xb05, #{
        "sdevicesUptimeS": #{ id: 4097, type: 35, manufacturer_code: global::MANUFACTURER_CODE },
        "sdevicesButton1Clicks": #{ id: 4098, type: 35, manufacturer_code: global::MANUFACTURER_CODE },
        "sdevicesButton2Clicks": #{ id: 4099, type: 35, manufacturer_code: global::MANUFACTURER_CODE },
        "sdevicesButton3Clicks": #{ id: 4100, type: 35, manufacturer_code: global::MANUFACTURER_CODE },
        "sdevicesRelay1Switches": #{ id: 4101, type: 35, manufacturer_code: global::MANUFACTURER_CODE },
        "sdevicesRelay2Switches": #{ id: 4102, type: 35, manufacturer_code: global::MANUFACTURER_CODE },
    })
}

fn gen_on_off_cluster() {
    custom_cluster("genOnOff", 0x6, #{
        "sdevicesRelayDecouple": #{ id: 4316, type: 16, manufacturer_code: global::MANUFACTURER_CODE, write: true },
    })
}

fn closures_window_covering_cluster() {
    custom_cluster("closuresWindowCovering", 0x102, #{
        "sdevicesCalibrationTime": #{ id: 4097, type: 33, manufacturer_code: global::MANUFACTURER_CODE, write: true, max: 65535 },
        "sdevicesMotorTimeout": #{ id: 4099, type: 33, manufacturer_code: global::MANUFACTURER_CODE, write: true, max: 65535 },
    })
}

fn hvac_thermostat_cluster() {
    custom_cluster("hvacThermostat", 0x201, #{
        "sdevicesRemoteTemperature": #{ id: 16385, type: 41, manufacturer_code: global::MANUFACTURER_CODE, write: true, min: -32768 },
        "sdevicesRemoteTemperatureCalibration": #{ id: 16386, type: 40, manufacturer_code: global::MANUFACTURER_CODE, write: true, min: -128 },
        "sdevicesSensorMode": #{ id: 16387, type: 48, manufacturer_code: global::MANUFACTURER_CODE, write: true, max: 2 },
        "sdevicesHeatingHysteresis": #{ id: 16409, type: 40, manufacturer_code: global::MANUFACTURER_CODE, write: true, min: -128 },
        "sdevicesMinLocalTemperatureLimit": #{ id: 16624, type: 41, manufacturer_code: global::MANUFACTURER_CODE, write: true, min: -32768 },
        "sdevicesMaxLocalTemperatureLimit": #{ id: 16625, type: 41, manufacturer_code: global::MANUFACTURER_CODE, write: true, min: -32768 },
        "sdevicesOutputMode": #{ id: 16640, type: 48, manufacturer_code: global::MANUFACTURER_CODE, write: true, max: 255 },
        "sdevicesLocalSensorType": #{ id: 16641, type: 48, manufacturer_code: global::MANUFACTURER_CODE, write: true, max: 255 },
        "sdevicesSensorError": #{ id: 16642, type: 25, manufacturer_code: global::MANUFACTURER_CODE },
        "sdevicesEventStatus": #{ id: 16643, type: 25, manufacturer_code: global::MANUFACTURER_CODE },
        "sdevicesRemoteSensorTimeout": #{ id: 16899, type: 33, manufacturer_code: global::MANUFACTURER_CODE, write: true, max: 65535 },
    })
}

fn hvac_user_interface_cfg_cluster() {
    custom_cluster("hvacUserInterfaceCfg", 0x204, #{
        "sdevicesBrightnessOperationsMode": #{ id: 8193, type: 33, manufacturer_code: global::MANUFACTURER_CODE, write: true, max: 65535 },
        "sdevicesBrightnessSteadyMode": #{ id: 8194, type: 33, manufacturer_code: global::MANUFACTURER_CODE, write: true, max: 65535 },
    })
}

// ---- sdevicesExtend ----

fn sdevices() { #{ manufacturer_code: global::MANUFACTURER_CODE } }

// `{[key]: value}`
fn keyed(key, value) { let m = #{}; m[key] = value; m }

// herdsman's `defaultResponseOptions`
fn default_response() { #{ disable_default_response: false } }

// sdevicesExtend.deviceInfo()
fn device_info() {
    extend(#{
        exposes: [e::text("serial_number", access::STATE_GET).with_label("Serial Number").with_category("diagnostic")],
        from_zigbee: [#{ cluster: "genBasic", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let result = #{};
            if msg.data.serialNumber != () { result.serial_number = js_string(msg.data.serialNumber); }
            result
        } }],
        to_zigbee: [#{ key: ["serial_number"], convert_get: |key, meta| [zcl::read("genBasic", ["serialNumber"])] }],
    })
}

// sdevicesExtend.onOffRelayDecouple()
fn relay_decouple() {
    enum_lookup(#{ name: "relay_mode", description: "Decoupled mode for button", cluster: "genOnOff", attribute: "sdevicesRelayDecouple",
        lookup: [["control_relay", 0], ["decoupled", 1]], manufacturer_code: global::MANUFACTURER_CODE })
}

// The LED settings of one state ("on" or "off"): herdsman's switch over the key
fn led_payload(key, value) {
    switch key {
        "led_indicator_on_enable" => { assert_string(value); [["ledIndicatorOnEnable", if value.to_upper() == "ON" { 1 } else { 0 }]] }
        "led_indicator_on_h" => [["ledIndicatorOnH", value]],
        "led_indicator_on_s" => [["ledIndicatorOnS", value]],
        "led_indicator_on_b" => [["ledIndicatorOnB", value]],
        "led_indicator_off_enable" => { assert_string(value); [["ledIndicatorOffEnable", if value.to_upper() == "ON" { 1 } else { 0 }]] }
        "led_indicator_off_h" => [["ledIndicatorOffH", value]],
        "led_indicator_off_s" => [["ledIndicatorOffS", value]],
        "led_indicator_off_b" => [["ledIndicatorOffB", value]],
        _ => [],
    }
}

fn led_keys(which) { ["enable", "h", "s", "b"].map(|k| `led_indicator_${which}_${k}`) }

fn led_attributes(which) {
    let w = if which == "on" { "On" } else { "Off" };
    [`ledIndicator${w}Enable`, `ledIndicator${w}H`, `ledIndicator${w}S`, `ledIndicator${w}B`]
}

// The values of the LED settings in a report, under their names (`postfix` with the endpoint's
// name for the legacy converter)
fn led_state(msg, meta, postfix) {
    let result = #{};
    for which in ["on", "off"] {
        let attributes = led_attributes(which);
        let keys = led_keys(which);
        for i in 0..4 {
            let v = msg.data[attributes[i]];
            if v == () { continue; }
            let name = if postfix { postfix_with_endpoint_name(keys[i], msg, meta) } else { keys[i] };
            result[name] = if i == 0 { on_off(v) } else { v };
        }
    }
    result
}

// The expose of one LED setting, `label_prefix` before its label (the legacy definitions' "(1) ")
fn led_exposes(which, label_prefix, state_text) {
    [
        e::binary(`led_indicator_${which}_enable`, access::ALL, "ON", "OFF").with_label(`${label_prefix}LED indication`).with_description(`Is LED indicator enabled in ${state_text}`),
        e::numeric(`led_indicator_${which}_h`, access::ALL).with_unit("°").with_value_min(0).with_value_max(359).with_label(`${label_prefix}Hue`).with_description(`Hue of LED in ${state_text}`),
        e::numeric(`led_indicator_${which}_s`, access::ALL).with_value_min(0).with_value_max(0xfe).with_label(`${label_prefix}Saturation`).with_description(`Saturation of LED in ${state_text}`),
        e::numeric(`led_indicator_${which}_b`, access::ALL).with_value_min(1).with_value_max(0xfe).with_label(`${label_prefix}Brightness`).with_description(`Brightness of LED in ${state_text}`),
    ]
}

// sdevicesExtend.ledIndicatorSettings()
fn led_indicator_settings() {
    extend(#{
        exposes: led_exposes("on", "", "ON state") + led_exposes("off", "", "OFF state"),
        from_zigbee: [#{ cluster: "manuSpecificSDevices", types: ["attributeReport", "readResponse"], convert: |msg, meta| led_state(msg, meta, false) }],
        to_zigbee: ["on", "off"].map(|which| #{ key: led_keys(which),
            convert_set: |key, value, meta| #{
                actions: [zcl::write("manuSpecificSDevices", led_payload(key, value), default_response())],
                state: keyed(key, value),
            },
            convert_get: |key, meta| [zcl::read("manuSpecificSDevices", led_attributes(which), default_response())] }),
    })
}

// sdevicesExtend.electricityMeter()
fn electricity_meter() {
    extend(#{
        exposes: [e::voltage().with_access(access::STATE_GET), e::current().with_access(access::STATE_GET), e::power().with_access(access::STATE_GET)],
        from_zigbee: [#{ cluster: "manuSpecificSDevices", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            if already_processed(msg, meta) { return (); }
            let payload = #{};
            for entry in [["rmsVoltageMv", "voltage"], ["rmsCurrentMa", "current"], ["activePowerMw", "power"]] {
                let v = msg.data[entry[0]];
                if v != () { payload[entry[1]] = v * 0.001; }
            }
            payload
        } }],
        to_zigbee: [
            #{ key: ["voltage"], convert_get: |key, meta| [zcl::read("manuSpecificSDevices", ["rmsVoltageMv"])] },
            #{ key: ["current"], convert_get: |key, meta| [zcl::read("manuSpecificSDevices", ["rmsCurrentMa"])] },
            #{ key: ["power"], convert_get: |key, meta| [zcl::read("manuSpecificSDevices", ["activePowerMw"])] },
        ],
    })
}

// sdevicesExtend.rtcStatus()
fn rtc_status() {
    extend(#{
        exposes: [e::list("rtc_status", access::STATE_GET, e::composite("rtc_status_list", "rtc_status_list", access::STATE_GET)
            .with_feature(e::binary("unavailable", access::STATE_GET, true, false).with_description("RTC hardware in unavailable"))
            .with_feature(e::binary("data_not_vaild", access::STATE_GET, true, false).with_description("RTC data is not valid")))
            .with_description("List of active RTC warnings")],
        to_zigbee: [#{ key: ["rtc_status"], convert_get: |key, meta| [zcl::read("manuSpecificSDevices", ["rtcStatus"])] }],
        from_zigbee: [#{ cluster: "manuSpecificSDevices", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let bitmap = msg.data.rtcStatus;
            if bitmap == () { return (); }
            #{ rtc_status: #{ unavailable: (bitmap & 0x01) != 0, data_not_vaild: (bitmap & 0x02) != 0 } }
        } }],
    })
}

// sdevicesExtend.thermostatSensorType()
fn thermostat_sensor_type() {
    enum_lookup(#{ name: "sensor_type", description: "Resistance of NTC sensor, default is 10 kOhm", cluster: "hvacThermostat",
        attribute: "sdevicesLocalSensorType", lookup: [["4p7K", 0], ["6p8K", 1], ["10K", 2], ["12K", 3], ["15K", 4], ["33K", 5], ["47K", 6]],
        manufacturer_code: global::MANUFACTURER_CODE })
}

fn pad2(v) { let s = js_string(v); if s.len() < 2 { "0" + s } else { s } }

// getWeeklySchedule of every day, heat only
fn get_weekly_schedule(options) {
    let actions = [];
    for bit in 0..7 {
        actions.push(zcl::command("hvacThermostat", "getWeeklySchedule", #{ daystoreturn: 1 << bit, modetoreturn: 1 }, options));
    }
    actions
}

// The setWeeklySchedule payload of one day
fn day_schedule(day_name, text) {
    let bit = global::DAYS.index_of(day_name.to_lower());
    if bit < 0 { throw `Invalid schedule: invalid day name, found: ${day_name}`; }
    if type_of(text) != "string" { throw `value[dayOfWeekName].split is not a function`; }
    let transitions = if text == "" { [] } else { text.split(" ") };
    transitions.sort();
    if transitions.len() > 10 { throw "Invalid schedule: days must have no more than 10 transitions"; }
    let payload = #{ dayofweek: 1 << bit, numoftrans: transitions.len(), mode: 1, transitions: [] };
    for transition in transitions {
        let matches = regex_match(`^(0[0-9]|1[0-9]|2[0-3]):([0-5][0-9])\/(\d+(\.5)?)$`, transition);
        if matches == () {
            throw `Invalid schedule: transitions must be in format HH:mm/temperature (e.g. 12:00/25.5), found: ${transition}`;
        }
        let temp = js_parse_float(matches[3]);
        if temp < 1 || temp > 50 {
            throw `Invalid schedule: temperature value must be between 1-50 (inclusive), found: ${js_string(temp)}`;
        }
        payload.transitions.push(#{ transitionTime: js_parse_int(matches[1]).to_int() * 60 + js_parse_int(matches[2]).to_int(), heatSetpoint: math_round(temp * 100) });
    }
    payload
}

// sdevicesExtend.thermostatWeeklySchedule()
// herdsman goes through the days in the payload's key order; a script sees them sorted by name,
// so days with differing schedules are sent in that order.
fn thermostat_weekly_schedule() {
    let days = ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"];
    extend(#{
        exposes: [days.reduce(|c, day| c.with_feature(e::text(day, access::STATE_SET)),
            e::composite("schedule", "weekly_schedule", access::ALL).with_description("The heating schedule to use when the operation mode is set to 'schedule'. " +
                "Up to 10 transitions can be defined per day, where a transition is expressed in the format 'HH:mm/temperature', each " +
                "separated by a space. The valid temperature range is 1-50°C."))],
        from_zigbee: [#{ cluster: "hvacThermostat", types: ["commandGetWeeklyScheduleRsp"], convert: |msg, meta| {
            let day = ();
            for i in 0..global::DAYS.len() {
                if (msg.data.dayofweek & (1 << i)) != 0 { day = global::DAYS[i]; break; }
            }
            // herdsman's `.find(..)[1]` of no day
            if day == () { throw "Cannot read properties of undefined (reading '1')"; }
            let transitions = msg.data.transitions.map(|t| `${pad2(t.transitionTime / 60)}:${pad2(t.transitionTime % 60)}/${js_string(t.heatSetpoint / 100.0)}`);
            transitions.sort();
            let schedule = meta.state.weekly_schedule ?? #{};
            schedule[day] = join(transitions, " ");
            #{ weekly_schedule: schedule }
        } }],
        to_zigbee: [#{ key: ["weekly_schedule"],
            convert_set: |key, value, meta| {
                assert_object(value, key);
                let reduced = [];
                for day_name in value.keys() {
                    let payload = day_schedule(day_name, value[day_name]);
                    let same = reduced.index_of(|x| json_stringify(x.transitions) == json_stringify(payload.transitions));
                    if same < 0 { reduced.push(payload); } else { reduced[same].dayofweek = reduced[same].dayofweek | payload.dayofweek; }
                }
                reduced.map(|payload| zcl::command("hvacThermostat", "setWeeklySchedule", payload)) + get_weekly_schedule(#{ disable_default_response: true })
            },
            convert_get: |key, meta| get_weekly_schedule(#{ disable_default_response: true }) }],
    })
}

// sdevicesExtend.childLock()
fn child_lock() {
    binary(#{ name: "child_lock", cluster: "manuSpecificSDevices", attribute: "childLock", description: "Enable child lock to prevent manual button operation",
        value_on: ["ON", 1], value_off: ["OFF", 0], manufacturer_code: global::MANUFACTURER_CODE })
}

// sdevicesExtend.deviceTemperature()
fn device_temperature() {
    numeric(#{ name: "device_temperature", cluster: "genDeviceTempCfg", attribute: "currentTemperature", description: "Temperature of the device",
        unit: "°C", access: "STATE_GET", entity_category: "diagnostic" })
}

// sdevicesExtend.emergencyShutoffRecovery()
fn emergency_shutoff_recovery() {
    enum_lookup(#{ name: "emergency_shutoff_recovery", cluster: "manuSpecificSDevices", attribute: "emergencyShutoffRecovery",
        description: "Condition of automatic recovery after emergency shutoff", lookup: [["disabled", 0], ["voltage_is_good", 1]],
        manufacturer_code: global::MANUFACTURER_CODE })
}

// sdevicesExtend.upperVoltageThreshold()
fn upper_voltage_threshold() {
    numeric(#{ name: "upper_voltage_threshold", cluster: "manuSpecificSDevices", attribute: "upperVoltageThreshold", description: "Upper voltage threshold",
        value_min: 230000, value_max: 260000, value_step: 1000, unit: "mV", manufacturer_code: global::MANUFACTURER_CODE })
}

// sdevicesExtend.lowerVoltageThreshold()
fn lower_voltage_threshold() {
    numeric(#{ name: "lower_voltage_threshold", cluster: "manuSpecificSDevices", attribute: "lowerVoltageThreshold",
        description: "Lower voltage threshold (use with caution)", value_min: 100000, value_max: 230000, value_step: 1000, unit: "mV",
        manufacturer_code: global::MANUFACTURER_CODE })
}

// sdevicesExtend.upperCurrentThreshold()
fn upper_current_threshold() {
    numeric(#{ name: "upper_current_threshold", cluster: "manuSpecificSDevices", attribute: "upperCurrentThreshold", description: "Upper current threshold",
        value_min: 100, value_max: 16000, value_step: 100, unit: "mA", manufacturer_code: global::MANUFACTURER_CODE })
}

// sdevicesExtend.temperatureThreshold(min, max)
fn temperature_threshold(min, max) {
    numeric(#{ name: "temperature_threshold", cluster: "manuSpecificSDevices", attribute: "upperTempThreshold",
        description: "Overtemperature threshold (use with caution)", value_min: min, value_max: max, value_step: 1, unit: "°C",
        manufacturer_code: global::MANUFACTURER_CODE })
}

// sdevicesExtend.deviceCustomDiagnostic(buttons, relays): telemetry, configured by none of them
fn device_custom_diagnostic(buttons, relays) {
    let extends = [
        without_configure(numeric(#{ name: "resets_count", cluster: "haDiagnostic", attribute: "numberOfResets", description: "(telemetry) Number of resets",
            entity_category: "diagnostic", access: "STATE_GET" })),
        without_configure(numeric(#{ name: "uptime", cluster: "haDiagnostic", attribute: "sdevicesUptimeS", description: "(telemetry) Device uptime, in seconds",
            entity_category: "diagnostic", unit: "s", access: "STATE_GET", manufacturer_code: global::MANUFACTURER_CODE })),
    ];
    for i in 1..=(if buttons < 3 { buttons } else { 3 }) {
        extends += without_configure(numeric(#{ name: `button_clicks_count_${i}`, cluster: "haDiagnostic", attribute: `sdevicesButton${i}Clicks`,
            description: `(telemetry) Total clicks count of button ${i}`, entity_category: "diagnostic", access: "STATE_GET",
            manufacturer_code: global::MANUFACTURER_CODE }));
    }
    for i in 1..=(if relays < 2 { relays } else { 2 }) {
        extends += without_configure(numeric(#{ name: `relay_switches_count_${i}`, cluster: "haDiagnostic", attribute: `sdevicesRelay${i}Switches`,
            description: `(telemetry) Total toggle count of relay ${i}`, entity_category: "diagnostic", access: "STATE_GET",
            manufacturer_code: global::MANUFACTURER_CODE, reporting: false }));
    }
    extends
}

// sdevicesExtend.ledIndicationType()
fn led_indication_type() {
    enum_lookup(#{ name: "led_indication_type", description: "Type of LED indication (ignored in cover controller mode). Either continuous light, or short flashes",
        cluster: "manuSpecificSDevices", attribute: "ledIndicationType", lookup: [["continuous", 0], ["flashes", 1]], manufacturer_code: global::MANUFACTURER_CODE })
}

// sdevicesExtend.powerProfile()
fn power_profile() {
    enum_lookup(#{ name: "power_profile", description: "Power Profile when neutral wire is absent: quick mode is for fastest device response; anti-flicker (af) modes have different polling intervals (in ms). Anti-flicker fallback mode is the safest one: device will fall back to it automatically if unstable behavior has been detected in more responsive mode",
        cluster: "manuSpecificSDevices", attribute: "powerProfile",
        lookup: [["quick", 0], ["af_250", 1], ["af_500", 2], ["af_750", 3], ["af_1000", 4], ["af_1250", 5], ["af_1750", 6], ["af_2000", 7], ["af_fallback", 254]],
        manufacturer_code: global::MANUFACTURER_CODE })
}

// sdevicesExtend.neutralPresence()
fn neutral_presence() {
    binary(#{ name: "neutral_presence", cluster: "manuSpecificSDevices", attribute: "neutralPresence", description: "Neutral wire presence status",
        value_on: ["YES", 1], value_off: ["NO", 0], access: "STATE_GET", manufacturer_code: global::MANUFACTURER_CODE })
}

// A read whose UNSUPPORTED_ATTRIBUTE answer is ignored (older firmware), any other failure logged
fn read_if_supported(cluster, attributes, options) {
    zcl::attempt([zcl::ignore_status([zcl::read(cluster, attributes, options)], ["UNSUPPORTED_ATTRIBUTE"])], [zcl::warn("Configure failed: {error}")])
}
