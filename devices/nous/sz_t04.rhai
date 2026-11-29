// Nous SZ-T04 — Temperature and humidity sensor with clock
// Port of the zigbee-herdsman-converters definition (src/devices/nous.ts).

// legacy.fz.nous_lcd_temperature_humidity_sensor
fn fz_lcd_sensor() {
    #{
        cluster: "manuSpecificTuya",
        types: ["commandDataResponse", "commandDataReport"],
        convert: |msg, meta| {
            let alarm = |v| switch v { 0 => "lower_alarm", 1 => "upper_alarm", 2 => "canceled", _ => () };
            let result = #{};
            for dp in msg.data.dpValues {
                let v = tuya::dp_value(dp);
                switch dp.dp {
                    1 => result.temperature = v / 10.0,
                    2 => result.humidity = v,
                    4 => result.battery = v,
                    9 => { let u = switch v { 0 => "celsius", 1 => "fahrenheit", _ => () }; if u != () { result.temperature_unit_convert = u; } }
                    10 => result.max_temperature = v / 10.0,
                    11 => result.min_temperature = v / 10.0,
                    12 => result.max_humidity = v,
                    13 => result.min_humidity = v,
                    14 => { let a = alarm.call(v); if a != () { result.temperature_alarm = a; } }
                    15 => { let a = alarm.call(v); if a != () { result.humidity_alarm = a; } }
                    19 => result.temperature_sensitivity = v / 10.0,
                    20 => result.humidity_sensitivity = v,
                    17 => result.temperature_report_interval = v,
                    18 => result.humidity_report_interval = v,
                }
            }
            result
        },
    }
}

// JavaScript `Math.round`
fn js_round(x) {
    (x.to_float() + 0.5).floor().to_int()
}

// legacy.tz.nous_lcd_temperature_humidity_sensor (publishes no state)
fn tz_lcd_sensor() {
    #{
        key: ["min_temperature", "max_temperature", "temperature_sensitivity", "temperature_unit_convert", "temperature_report_interval",
              "min_humidity", "max_humidity", "humidity_sensitivity", "humidity_report_interval"],
        convert_set: |key, value, meta| {
            switch key {
                // `["celsius", "fahrenheit"].indexOf(value)`, -1 is sent as 255
                "temperature_unit_convert" => tuya::send_dp(9, tuya::DP_ENUM, switch value { "celsius" => 0, "fahrenheit" => 1, _ => 255 }),
                "min_temperature" => tuya::send_dp(11, tuya::DP_VALUE, js_round(value * 10)),
                "max_temperature" => tuya::send_dp(10, tuya::DP_VALUE, js_round(value * 10)),
                "temperature_sensitivity" => tuya::send_dp(19, tuya::DP_VALUE, js_round(value * 10)),
                "humidity_sensitivity" => tuya::send_dp(20, tuya::DP_VALUE, value),
                "min_humidity" => tuya::send_dp(13, tuya::DP_VALUE, js_round(value)),
                "max_humidity" => tuya::send_dp(12, tuya::DP_VALUE, js_round(value)),
                "temperature_report_interval" => tuya::send_dp(17, tuya::DP_VALUE, value),
                "humidity_report_interval" => tuya::send_dp(18, tuya::DP_VALUE, value),
            }
        },
    }
}

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_lve3dvpy" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_c7emyjom" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_locansqn" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_qrztc3ev" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_snloy4rw" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_eanjj2pa" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ydrdfkim" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_locansqn" },
    ],
    model: "SZ-T04",
    vendor: "Nous",
    description: "Temperature and humidity sensor with clock",
    white_label: [
        #{ vendor: "Tuya", model: "TH01Z", description: "Temperature and humidity sensor with clock", fingerprint: [#{ manufacturer_name: "_TZE200_locansqn" }] },
    ],
    from_zigbee: [fz_lcd_sensor()],
    to_zigbee: [tz_lcd_sensor()],
    extend: [tuya::base(#{ force_time_updates: true, time_start: "1970" })],
    configure: [zcl::bind("genBasic", #{ endpoint: 1 })],
    exposes: [
        e::numeric("temperature", access::STATE).with_unit("°C").with_description("Measured temperature value"),
        e::numeric("humidity", access::STATE).with_unit("%").with_description("Measured relative humidity"),
        e::numeric("battery", access::STATE).with_unit("%").with_value_min(0).with_value_max(100).with_description("Remaining battery in %, can take up to 24 hours before reported").with_category("diagnostic"),
        e::numeric("temperature_report_interval", access::STATE_SET).with_unit("min").with_value_min(5).with_value_max(120).with_value_step(5).with_description("Temperature Report interval"),
        e::numeric("humidity_report_interval", access::STATE_SET).with_unit("min").with_value_min(5).with_value_max(120).with_value_step(5).with_description("Humidity Report interval"),
        e::enum_("temperature_unit_convert", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Current display unit"),
        e::enum_("temperature_alarm", access::STATE, ["canceled", "lower_alarm", "upper_alarm"]).with_description("Temperature alarm status"),
        e::numeric("max_temperature", access::STATE_SET).with_unit("°C").with_value_min(-20).with_value_max(60).with_description("Alarm temperature max"),
        e::numeric("min_temperature", access::STATE_SET).with_unit("°C").with_value_min(-20).with_value_max(60).with_description("Alarm temperature min"),
        e::numeric("temperature_sensitivity", access::STATE_SET).with_unit("°C").with_value_min(0.1).with_value_max(50).with_value_step(0.1).with_description("Temperature sensitivity"),
        e::enum_("humidity_alarm", access::STATE, ["canceled", "lower_alarm", "upper_alarm"]).with_description("Humidity alarm status"),
        e::numeric("max_humidity", access::STATE_SET).with_unit("%").with_value_min(0).with_value_max(100).with_description("Alarm humidity max"),
        e::numeric("min_humidity", access::STATE_SET).with_unit("%").with_value_min(0).with_value_max(100).with_description("Alarm humidity min"),
        e::numeric("humidity_sensitivity", access::STATE_SET).with_unit("%").with_value_min(1).with_value_max(100).with_value_step(1).with_description("Humidity sensitivity"),
    ],
});
