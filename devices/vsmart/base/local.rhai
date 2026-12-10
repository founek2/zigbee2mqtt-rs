// Modern extends local to herdsman's src/devices/vsmart.ts (`mLocal`): LED / vibration settings
// sent as manufacturer specific commands of the custom cluster vsmartSwitchControl (ID 0x0000,
// manufacturer 0x1379), each with one LIST_UINT8 parameter (the bytes as they are). Scripts use
// them with `import "local";` as `local::led_color_control()`, ...

// entity.command("vsmartSwitchControl", <id>, {data}, {manufacturerCode, disableDefaultResponse})
fn command(id, data) {
    zcl::command("vsmartSwitchControl", id, data, #{ manufacturer_code: 0x1379, disable_response: true })
}

// `Number(value)` within 0..=max, else the error (a missing value is NaN, not 0)
fn checked(value, max, error) {
    if value == () { throw error; }
    let n = js_number(value);
    if n.is_nan || n < 0 || n > max { throw error; }
    n
}

// Math.round(percentage * 255 / 100)
fn to_byte(percentage) { math_round(percentage * 255 / 100.0).to_int() }

fn percent(name, description) {
    e::numeric(name, access::SET).with_value_min(0).with_value_max(100).with_value_step(1).with_unit("%").with_description(description)
}

fn hour(name, description) {
    e::numeric(name, access::SET).with_value_min(0).with_value_max(23).with_value_step(1).with_unit("h").with_description(description)
}

// mLocal.ledColorControl: setLedColor [r, g, b, 1 for ON / 0 for OFF]
fn led_color_control() {
    extend(#{
        exposes: [
            e::text("led_indicator_color_on", access::SET).with_description("LED indicator color when switch is ON (hex format: #RRGGBB, e.g., #ff0000 for red)"),
            e::text("led_indicator_color_off", access::SET).with_description("LED indicator color when switch is OFF (hex format: #RRGGBB, e.g., #ffffff for white)"),
        ],
        to_zigbee: [#{ key: ["led_indicator_color_on", "led_indicator_color_off"],
            convert_set: |key, value, meta| {
                let hex = js_string(value);
                hex.trim();
                if hex.starts_with("#") { hex = hex.sub_string(1); }
                let valid = hex.len() == 6;
                for c in hex.chars() {
                    if !((c >= '0' && c <= '9') || (c >= 'a' && c <= 'f') || (c >= 'A' && c <= 'F')) { valid = false; }
                }
                if !valid { throw "Invalid color format. Expected hex format: #RRGGBB (e.g., #ff0000)"; }
                let rgb = [parse_int(hex.sub_string(0, 2), 16), parse_int(hex.sub_string(2, 2), 16), parse_int(hex.sub_string(4, 2), 16)];
                rgb.push(if key == "led_indicator_color_on" { 1 } else { 0 });
                hex.make_lower();
                let state = #{};
                state[key] = "#" + hex;
                #{ actions: [command(0xf3, rgb)], state: state }
            } }],
    })
}

// mLocal.vibrationIntensityControl: setVibrationIntensity [round(intensity / 100 * 255)]
fn vibration_intensity_control() {
    extend(#{
        exposes: [percent("vibration_intensity", "Button vibration intensity (0-100%)")],
        to_zigbee: [#{ key: ["vibration_intensity"],
            convert_set: |key, value, meta| {
                let n = checked(value, 100, "Invalid vibration intensity. Expected: 0-100");
                #{ actions: [command(0xf0, [math_round(n / 100.0 * 255).to_int()])], state: #{ vibration_intensity: n } }
            } }],
    })
}

// mLocal.timePeriodControl: setTimePeriod [morning, evening, night start hours * 4]
fn time_period_control() {
    extend(#{
        exposes: [e::composite("time_periods", "time_periods", access::SET)
            .with_feature(hour("morning_start_hour", "Morning period start hour (0-23)"))
            .with_feature(hour("evening_start_hour", "Evening period start hour (0-23)"))
            .with_feature(hour("night_start_hour", "Night period start hour (0-23)"))
            .with_description("Time period settings for switch behavior. Morning must start before evening, evening must start before night.")],
        to_zigbee: [#{ key: ["time_periods"],
            convert_set: |key, periods, meta| {
                let morning = checked(periods.morning_start_hour, 23, "Invalid morning start hour. Expected: 0-23");
                let evening = checked(periods.evening_start_hour, 23, "Invalid evening start hour. Expected: 0-23");
                let night = checked(periods.night_start_hour, 23, "Invalid night start hour. Expected: 0-23");
                if morning >= evening {
                    throw `Morning period (${js_string(morning)}:00) must start before evening period (${js_string(evening)}:00)`;
                }
                if evening >= night {
                    throw `Evening period (${js_string(evening)}:00) must start before night period (${js_string(night)}:00)`;
                }
                let data = [morning * 4, evening * 4, night * 4].map(|h| h.to_int());
                #{ actions: [command(0xf5, data)], state: #{ time_periods: periods } }
            } }],
    })
}

// createLedIntensityConverter: setLedIntensity [round(percentage * 255 / 100), period, 0]
fn led_intensity(key, period, name) {
    #{ key: [key],
       convert_set: |k, value, meta| {
           let n = checked(value, 100, `Invalid ${name} LED intensity. Expected: 0-100%`);
           let state = #{};
           state[k] = n;
           #{ actions: [command(0xf2, [to_byte(n), period, 0])], state: state }
       } }
}

// mLocal.ledIntensityControl
fn led_intensity_control() {
    extend(#{
        exposes: [
            percent("morning_led_intensity", "LED intensity for morning period (0-100%)"),
            percent("evening_led_intensity", "LED intensity for evening period (0-100%)"),
            percent("night_led_intensity", "LED intensity for night period (0-100%)"),
        ],
        to_zigbee: [led_intensity("morning_led_intensity", 0, "morning"),
                    led_intensity("evening_led_intensity", 1, "evening"),
                    led_intensity("night_led_intensity", 2, "night")],
    })
}

// mLocal.ledBrightnessLevelsControl: setLedBrightnessLevel [0, high], [1, medium], [2, low],
// 100 ms apart
fn led_brightness_levels_control() {
    extend(#{
        exposes: [e::composite("led_brightness_levels", "led_brightness_levels", access::SET)
            .with_feature(percent("low_brightness_percent", "Low brightness level percentage (0-100%)"))
            .with_feature(percent("medium_brightness_percent", "Medium brightness level percentage (0-100%)"))
            .with_feature(percent("high_brightness_percent", "High brightness level percentage (0-100%)"))
            .with_description("LED brightness levels for different intensity settings. Low must be lower than medium, Medium must be lower than high.")],
        to_zigbee: [#{ key: ["led_brightness_levels"],
            convert_set: |key, levels, meta| {
                let low = checked(levels.low_brightness_percent, 100, "Invalid low brightness percentage. Expected: 0-100");
                let medium = checked(levels.medium_brightness_percent, 100, "Invalid medium brightness percentage. Expected: 0-100");
                let high = checked(levels.high_brightness_percent, 100, "Invalid high brightness percentage. Expected: 0-100");
                if low >= medium {
                    throw `Low brightness (${js_string(low)}%) must be lower than medium brightness (${js_string(medium)}%)`;
                }
                if medium >= high {
                    throw `Medium brightness (${js_string(medium)}%) must be lower than high brightness (${js_string(high)}%)`;
                }
                // `await utils.sleep(COMMAND_DELAY_MS)` between the commands
                #{ actions: [command(0xf4, [0, to_byte(high)]), zcl::wait(100),
                             command(0xf4, [1, to_byte(medium)]), zcl::wait(100),
                             command(0xf4, [2, to_byte(low)])],
                   state: #{ led_brightness_levels: levels } }
            } }],
    })
}

fn all_controls() {
    [led_color_control(), vibration_intensity_control(), time_period_control(), led_intensity_control(),
     led_brightness_levels_control()]
}
