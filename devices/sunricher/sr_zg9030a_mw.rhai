// Sunricher SR-ZG9030A-MW — Zigbee compatible ceiling mount occupancy sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9030A-MW").

device(#{
    zigbee_model: ["ZG9030A-MW"],
    model: "SR-ZG9030A-MW",
    vendor: "Sunricher",
    description: "Zigbee compatible ceiling mount occupancy sensor",
    multi_endpoint: true,

    exposes: [
        e::enum_("model", access::SET, ["HK-DIM", "ZG9030A-MW"]).with_description("Model of the device").with_category("config"),
    ],
    to_zigbee: [sunricher::tz_set_model()],

    extend: [
        numeric(#{ name: "light_pwm_frequency", cluster: "genBasic", attribute: #{ id: 36865, type: 33 }, value_min: 0, value_max: 65535, description: "Light PWM frequency (0-65535, default: 3300)", entity_category: "config", access: "ALL" }),
        enum_lookup(#{ name: "brightness_curve", cluster: "genBasic", attribute: #{ id: 34822, type: 32 }, lookup: [["linear", 0], ["gamma_logistics_1_5", 15], ["gamma_logistics_1_8", 18]], description: "Brightness curve (default: Linear)", entity_category: "config", access: "ALL" }),
        enum_lookup(#{ name: "start_up_on_off", cluster: "genOnOff", attribute: #{ id: 16387, type: 48 }, lookup: [["last_state", 255], ["on", 1], ["off", 0]], description: "Start up on/off (default: last_state)", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "motion_sensor_light_duration", cluster: "genBasic", attribute: #{ id: 35074, type: 33 }, value_min: 0, value_max: 65535, unit: "s", description: "Motion sensor light duration (0s-65535s, default: 5s)", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "motion_sensor_light_sensitivity", cluster: "genBasic", attribute: #{ id: 35075, type: 33 }, value_min: 0, value_max: 255, description: "Motion sensor light sensitivity (0-255, default: 0)", entity_category: "config", access: "ALL" }),
        enum_lookup(#{ name: "motion_sensor_working_mode", cluster: "genBasic", attribute: #{ id: 35076, type: 32 }, lookup: [["automatic", 0], ["manual", 1]], description: "Motion sensor working mode (default: Automatic)", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "motion_sensor_sensing_distance", cluster: "genBasic", attribute: #{ id: 35077, type: 32 }, value_min: 0, value_max: 15, description: "Motion sensor sensing distance (0-15, default: 1)", entity_category: "config", access: "ALL" }),
        enum_lookup(#{ name: "motion_sensor_microwave_switch", cluster: "genBasic", attribute: #{ id: 35078, type: 32 }, lookup: [["on", 1], ["off", 0]], description: "Motion sensor microwave switch (default: On)", entity_category: "config", access: "ALL" }),
        enum_lookup(#{ name: "motion_sensor_onoff_broadcast", cluster: "genBasic", attribute: #{ id: 35079, type: 32 }, lookup: [["on", 1], ["off", 0]], description: "Motion sensor on/off broadcast (default: On)", entity_category: "config", access: "ALL" }),
        enum_lookup(#{ name: "motion_sensor_light_state", cluster: "genBasic", attribute: #{ id: 35084, type: 32 }, lookup: [["on", 1], ["off", 0]], description: "Motion sensor light state (default: On)", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "motion_sensor_in_pwm_brightness", cluster: "genBasic", attribute: #{ id: 35080, type: 33 }, value_min: 0, value_max: 1000, unit: "lux", description: "Motion sensor IN PWM brightness (0-1000 lux, default: 0)", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "motion_sensor_in_pwm_output", cluster: "genBasic", attribute: #{ id: 35081, type: 32 }, value_min: 0, value_max: 254, description: "Motion sensor IN PWM output (0-254, default: 254)", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "motion_sensor_leave_pwm_output", cluster: "genBasic", attribute: #{ id: 35082, type: 32 }, value_min: 0, value_max: 100, unit: "%", description: "Motion sensor LEAVE PWM output (0%-100%, default: 0%)", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "motion_sensor_leave_delay", cluster: "genBasic", attribute: #{ id: 35073, type: 33 }, value_min: 0, value_max: 65535, unit: "s", description: "Motion sensor LEAVE delay (0s-65535s, default: 0s)", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "motion_sensor_pwm_output_after_delay", cluster: "genBasic", attribute: #{ id: 35083, type: 32 }, value_min: 0, value_max: 100, unit: "%", description: "Motion sensor PWM output after delay (0%-100%, default: 0%)", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "linearity_error_ratio_lux", cluster: "genBasic", attribute: #{ id: 35085, type: 33 }, value_min: 100, value_max: 10000, description: "Linearity error ratio coefficient for LUX measurement. 1000 means 1000‰ (default). Increasing this value magnifies the LUX measurement linearly, decreasing minifies it. For example, 1001 means 1.001x, 500 means 0.5x.", entity_category: "config", access: "ALL" }),
        numeric(#{ name: "fixed_deviation_lux", cluster: "genBasic", attribute: #{ id: 35086, type: 41 }, value_min: -100, value_max: 100, description: "Fixed deviation of LUX measurement. Signed 2-byte integer. Positive value increases, negative value decreases the measured LUX. For example, 100 means +100 LUX, -100 means -100 LUX.", entity_category: "config", access: "ALL" }),
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3]] }),
        light(#{ configure_reporting: true }),
        occupancy(#{ endpoint_names: ["2"] }),
        illuminance(#{ endpoint_names: ["3"] }),
        commands_on_off(),
        commands_level_ctrl(),
    ],
});
