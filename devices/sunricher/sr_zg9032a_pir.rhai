// Sunricher SR-ZG9032A-PIR — Zigbee motion sensor + light sensor + 0-10V dimming
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9032A-PIR").

device(#{
    zigbee_model: ["HK-DIM-PIR"],
    model: "SR-ZG9032A-PIR",
    vendor: "Sunricher",
    description: "Zigbee motion sensor + light sensor + 0-10V dimming",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3]] }),
        light(#{ endpoint_names: ["1"] }),
        occupancy(#{ endpoint_names: ["2"] }),
        illuminance(#{ endpoint_names: ["3"] }),
        commands_on_off(#{ endpoint_names: ["1"] }),
        commands_level_ctrl(#{ endpoint_names: ["1"] }),
        enum_lookup(#{ name: "dimming_brightness_curve", cluster: "genBasic", attribute: #{ id: 34822, type: 32 }, lookup: [["linear", 0], ["gamma_1_5", 15], ["gamma_1_8", 18]], description: "Dimming brightness curve. Options: linear, gamma 1.5, gamma 1.8. Default: linear.", entity_category: "config", access: "ALL", manufacturer_code: 4644 }),
        numeric(#{ name: "motion_sensor_lux_threshold", cluster: "genBasic", attribute: #{ id: 35075, type: 33 }, value_min: 0, value_max: 65535, description: "Daylight sensor lux threshold. When the measured lux is below this value, the light is allowed to turn on. Set to minimum value to disable this function. Default: disabled.", entity_category: "config", access: "ALL", manufacturer_code: 4644 }),
        numeric(#{ name: "motion_sensor_sensitivity", cluster: "genBasic", attribute: #{ id: 35077, type: 32 }, value_min: 0, value_max: 15, description: "Motion sensor sensitivity. 0 is highest sensitivity, 15 is lowest. Default: 1.", entity_category: "config", access: "ALL", manufacturer_code: 4644 }),
        enum_lookup(#{ name: "brightness_module_enable", cluster: "genBasic", attribute: #{ id: 35084, type: 32 }, lookup: [["disabled", 0], ["enabled", 1]], description: "Enable or disable the brightness module. Options: enabled, disabled. Default: enabled.", entity_category: "config", access: "ALL", manufacturer_code: 4644 }),
        numeric(#{ name: "light_on_time", cluster: "genBasic", attribute: #{ id: 35074, type: 33 }, value_min: 0, value_max: 65535, unit: "s", description: "Light on time (first delay). When motion is detected and then the area is vacated, this is the time the light stays on. Unit: seconds. Default: 60 seconds.", entity_category: "config", access: "ALL", manufacturer_code: 4644 }),
        numeric(#{ name: "pwm_brightness_value", cluster: "genBasic", attribute: #{ id: 35080, type: 33 }, value_min: 0, value_max: 1000, unit: "lux", description: "Brightness value for PWM output when motion is detected. 0 disables this function. Default: disabled.", entity_category: "config", access: "ALL", manufacturer_code: 4644 }),
        numeric(#{ name: "pwm_output_percentage", cluster: "genBasic", attribute: #{ id: 35081, type: 32 }, value_min: 0, value_max: 254, unit: "%", description: "PWM output percentage when motion is detected. Range: 0-100%. Default: 100%.", entity_category: "config", access: "ALL", manufacturer_code: 4644 }),
        numeric(#{ name: "light_status_after_first_delay", cluster: "genBasic", attribute: #{ id: 35082, type: 32 }, value_min: 0, value_max: 254, unit: "%", description: "Light status after the first delay expires, during the second delay. Range: 0-100%. Default: 0% (off).", entity_category: "config", access: "ALL", manufacturer_code: 4644 }),
        numeric(#{ name: "second_delay_time", cluster: "genBasic", attribute: #{ id: 35073, type: 33 }, value_min: 0, value_max: 65535, unit: "s", description: "Duration of the second delay after the first delay expires. Unit: seconds. Default: 60 seconds.", entity_category: "config", access: "ALL", manufacturer_code: 4644 }),
        numeric(#{ name: "light_status_after_second_delay", cluster: "genBasic", attribute: #{ id: 35083, type: 32 }, value_min: 0, value_max: 254, unit: "%", description: "Light status after the second delay expires. Range: 0-100%. Default: 0% (off).", entity_category: "config", access: "ALL", manufacturer_code: 4644 }),
        numeric(#{ name: "linearity_error_ratio_lux", cluster: "genBasic", attribute: #{ id: 35085, type: 33 }, value_min: 100, value_max: 10000, description: "Linearity error ratio coefficient for LUX measurement. 1000 means 1000‰ (default). Increasing this value magnifies the LUX measurement linearly, decreasing minifies it.", entity_category: "config", access: "ALL", manufacturer_code: 4644 }),
        numeric(#{ name: "fixed_deviation_lux", cluster: "genBasic", attribute: #{ id: 35086, type: 41 }, value_min: -100, value_max: 100, description: "Fixed deviation of LUX measurement. Positive value increases, negative value decreases the measured LUX.", entity_category: "config", access: "ALL", manufacturer_code: 4644 }),
    ],
});
