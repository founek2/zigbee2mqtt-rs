// Sunricher SR-ZG9032A-MW — Zigbee compatible fixture with integrated occupancy sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9032A-MW").

device(#{
    zigbee_model: ["HK-DIM-MW2"],
    model: "SR-ZG9032A-MW",
    vendor: "Sunricher",
    description: "Zigbee compatible fixture with integrated occupancy sensor",
    multi_endpoint: true,

    extend: [
        identify(),
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3]] }),
        light(#{ configure_reporting: true, endpoint_names: ["1"] }),
        occupancy(#{ endpoint_names: ["2"] }),
        illuminance(#{ endpoint_names: ["3"] }),
        commands_scenes(#{ endpoint_names: ["1"] }),
        commands_on_off(),
        commands_level_ctrl(),
        numeric(#{ name: "network_join_search_count", cluster: "genBasic", attribute: #{ id: 36864, type: 32 }, value_min: 1, value_max: 255, description: "How many times will the device search and join a Zigbee network, searching every 15 seconds. Default: 2 (1~255, 255 means always searching)", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "light_pwm_frequency", cluster: "genBasic", attribute: #{ id: 36865, type: 33 }, value_min: 0, value_max: 65535, description: "Light PWM Frequency. Works after reset power of the device. DO NOT set the PWM frequency too high which will affect the dimming resolution. Default: 3300", entity_category: "config", access: "ALL" }),
        enum_lookup(#{ name: "dimming_brightness_curve", cluster: "genBasic", attribute: #{ id: 34822, type: 32 }, lookup: [["linear", 0], ["gamma_1_5", 15], ["gamma_1_8", 18]], description: "Dimming brightness curve. Options: linear, gamma 1.5, gamma 1.8. Default: linear.", entity_category: "config", access: "ALL" }),
        enum_lookup(#{ name: "start_up_on_off", cluster: "genOnOff", attribute: #{ id: 16387, type: 48 }, lookup: [["off", 0], ["on", 1], ["last_state", 255]], description: "Device power-on state. Options: off, on, restore previous state. Default: restore previous state.", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "motion_sensor_lux_threshold", cluster: "genBasic", attribute: #{ id: 35075, type: 33 }, value_min: 0, value_max: 65535, description: "Daylight sensor lux threshold. When the measured lux is below this value, the light is allowed to turn on. Set to minimum value to disable this function. Default: disabled.", entity_category: "config", access: "ALL" }),
        enum_lookup(#{ name: "motion_sensor_operation_mode", cluster: "genBasic", attribute: #{ id: 35076, type: 32 }, lookup: [["auto", 0], ["manual", 1]], description: "Motion sensor operation mode. Options: auto (PWM output on motion), manual (PWM controlled by gateway or switch). Default: auto.", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "motion_sensor_sensitivity", cluster: "genBasic", attribute: #{ id: 35077, type: 32 }, value_min: 0, value_max: 15, description: "Motion sensor sensitivity. 0 is highest sensitivity, 15 is lowest. Default: 1.", entity_category: "config", access: "ALL" }),
        enum_lookup(#{ name: "motion_sensor_microwave_detection", cluster: "genBasic", attribute: #{ id: 35078, type: 32 }, lookup: [["disabled", 0], ["enabled", 1]], description: "Enable or disable microwave detection. Options: enabled, disabled. Default: enabled.", entity_category: "config", access: "ALL" }),
        enum_lookup(#{ name: "touchlink_onoff_broadcast", cluster: "genBasic", attribute: #{ id: 35079, type: 32 }, lookup: [["do_not_send", 0], ["send", 1]], description: "Send ON/OFF command to touchlink or binding devices. Options: send, do not send. Default: send.", entity_category: "config", access: "ALL" }),
        enum_lookup(#{ name: "brightness_module_enable", cluster: "genBasic", attribute: #{ id: 35084, type: 32 }, lookup: [["disabled", 0], ["enabled", 1]], description: "Enable or disable the brightness module. Options: enabled, disabled. Default: enabled.", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "light_on_time", cluster: "genBasic", attribute: #{ id: 35074, type: 33 }, value_min: 0, value_max: 65535, unit: "s", description: "Light on time (first delay). When motion is detected and then the area is vacated, this is the time the light stays on. Unit: seconds. Default: 60 seconds.", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "pwm_brightness_value", cluster: "genBasic", attribute: #{ id: 35080, type: 33 }, value_min: 0, value_max: 1000, unit: "lux", description: "Brightness value for PWM output when motion is detected. 0 disables this function. Default: disabled.", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "pwm_output_percentage", cluster: "genBasic", attribute: #{ id: 35081, type: 32 }, value_min: 0, value_max: 254, unit: "%", description: "PWM output percentage when motion is detected. Range: 0-100%. Default: 100%.", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "light_status_after_first_delay", cluster: "genBasic", attribute: #{ id: 35082, type: 32 }, value_min: 0, value_max: 254, unit: "%", description: "Light status after the first delay expires, during the second delay. Range: 0-100%. Default: 0% (off).", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "second_delay_time", cluster: "genBasic", attribute: #{ id: 35073, type: 33 }, value_min: 0, value_max: 65535, unit: "s", description: "Duration of the second delay after the first delay expires. Unit: seconds. Default: 60 seconds.", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "light_status_after_second_delay", cluster: "genBasic", attribute: #{ id: 35083, type: 32 }, value_min: 0, value_max: 254, unit: "%", description: "Light status after the second delay expires. Range: 0-100%. Default: 0% (off).", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "linearity_error_ratio_lux", cluster: "genBasic", attribute: #{ id: 35085, type: 33 }, value_min: 100, value_max: 10000, description: "Linearity error ratio coefficient for LUX measurement. 1000 means 1000‰ (default). Increasing this value magnifies the LUX measurement linearly, decreasing minifies it. For example, 1001 means 1.001x, 500 means 0.5x.", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "fixed_deviation_lux", cluster: "genBasic", attribute: #{ id: 35086, type: 41 }, value_min: -100, value_max: 100, description: "Fixed deviation of LUX measurement. Signed 2-byte integer. Positive value increases, negative value decreases the measured LUX. For example, 100 means +100 LUX, -100 means -100 LUX.", entity_category: "config", access: "ALL" }),
    ],
});
