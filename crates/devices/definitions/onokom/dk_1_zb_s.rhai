// ONOKOM DK-1-ZB-S — Adapter for household Daikin systems
// Port of the zigbee-herdsman-converters definition (src/devices/onokom.ts, "DK-1-ZB-S").

device(#{
    zigbee_model: ["DK-1-ZB-S"],
    model: "DK-1-ZB-S",
    vendor: "ONOKOM",
    description: "Adapter for household Daikin systems",
    ota: true,

    extend: [
        custom_cluster("hvacThermostat", 513, #{ "mode": #{ id: 18179, type: 48, write: true }, "horizontalVanes": #{ id: 18176, type: 48, write: true }, "verticalVanes": #{ id: 18177, type: 48, write: true }, "vanesSwing": #{ id: 18178, type: 48, write: true }, "statusLed": #{ id: 18180, type: 48, write: true }, "sleepMode": #{ id: 18216, type: 16, write: true }, "ionization": #{ id: 18208, type: 16, write: true }, "selfCleaning": #{ id: 18209, type: 16, write: true }, "moldProtection": #{ id: 18210, type: 16, write: true }, "externalAirTemperature": #{ id: 18257, type: 41, write: true }, "externalTemperatureSensorValidityPeriod": #{ id: 18258, type: 33, write: true }, "screenLight": #{ id: 18225, type: 16, write: true }, "acConnected": #{ id: 18228, type: 48 }, "allowTheUseOfAnExternalTemperatureSensor": #{ id: 18256, type: 48, write: true }, "ecoMode": #{ id: 18215, type: 16, write: true }, "screenLowBright": #{ id: 18227, type: 16, write: true }, "disableScreenWhenPowerOff": #{ id: 18226, type: 16, write: true }, "indoorHeatExchangerTemperature": #{ id: 18240, type: 33 }, "beeper": #{ id: 18224, type: 16, write: true }, "smartSleepMode": #{ id: 18230, type: 48, write: true }, "smartEye": #{ id: 18229, type: 48, write: true }, "outdoorHeatExchangerTemperature": #{ id: 18241, type: 33 }, "heating8Deg": #{ id: 18212, type: 16, write: true }, "gentleWind": #{ id: 18213, type: 16, write: true } }),
        custom_cluster("hvacFanCtrl", 514, #{ "fanSpeed": #{ id: 18176, type: 48, write: true }, "smartFanSpeed": #{ id: 18177, type: 48, write: true }, "quietMode": #{ id: 18192, type: 16, write: true }, "turboMode": #{ id: 18193, type: 16, write: true }, "currentFanRpm": #{ id: 18212, type: 48 }, "currentCompressorPower": #{ id: 18209, type: 48 }, "compressorPowerLimit": #{ id: 18208, type: 48, write: true }, "targetFanRpm": #{ id: 18211, type: 48, write: true }, "targetCompressorPower": #{ id: 18210, type: 48 } }),
        enum_lookup(#{ name: "ac_connected", cluster: "hvacThermostat", attribute: "acConnected", lookup: [["disconnected", 0], ["invalid_data_recieved", 1], ["connected_with_issues", 2], ["connected", 3]], description: "AC connected", access: "STATE" }),
        on_off(#{ power_on_behavior: false, description: "On/off state" }),
        numeric(#{ name: "current_temperature", cluster: "hvacThermostat", attribute: "localTemp", scale: 100, unit: "°C", description: "Indoor air temperature", access: "STATE" }),
        numeric(#{ name: "target_temperature", cluster: "hvacThermostat", attribute: "occupiedCoolingSetpoint", value_min: 16, value_max: 32, value_step: 0.5, scale: 100, unit: "°C", description: "Target temperature" }),
        enum_lookup(#{ name: "system_mode", cluster: "hvacThermostat", attribute: "systemMode", lookup: [["off", 0], ["auto", 1], ["cool", 3], ["heat", 4], ["fan_only", 7], ["dry", 8]], description: "Active mode" }),
        enum_lookup(#{ name: "mode", cluster: "hvacThermostat", attribute: "mode", lookup: [["heat", 1], ["cool", 2], ["auto", 3], ["dry", 4], ["fan_only", 5]], description: "Mode", manufacturer_code: 18179 }),
        enum_lookup(#{ name: "allow_the_use_of_an_external_temperature_sensor", cluster: "hvacThermostat", attribute: "allowTheUseOfAnExternalTemperatureSensor", lookup: [["No", 0], ["Yes", 1]], description: "Allow the use of an external temperature sensor", manufacturer_code: 18179 }),
        numeric(#{ name: "external_air_temperature", attribute: "externalAirTemperature", cluster: "hvacThermostat", value_min: -50, value_max: 50, value_step: 1, scale: 100, unit: "°C", description: "External air temperature", manufacturer_code: 18179 }),
        numeric(#{ name: "external_temperature_sensor_validity_period", attribute: "externalTemperatureSensorValidityPeriod", cluster: "hvacThermostat", value_min: 0, value_max: 100, value_step: 1, description: "External temperature sensor validity period", manufacturer_code: 18179 }),
        numeric(#{ name: "outdoor_air_temperature", cluster: "hvacThermostat", attribute: "outdoorTemp", scale: 100, unit: "°C", description: "Outdoor air temperature", access: "STATE" }),
        numeric(#{ name: "zb_fan_speed", cluster: "hvacFanCtrl", attribute: "fanMode", value_min: 1, value_max: 5, value_step: 1, description: "Fan speed modes: Auto(5), Low(1), Medium(2), Maximum(3)" }),
        numeric(#{ name: "vertical_vanes", cluster: "hvacThermostat", attribute: "verticalVanes", value_min: 0, value_max: 1, value_step: 1, description: "Vertical vanes: Stopped(0), Swing(1)", manufacturer_code: 18179 }),
        numeric(#{ name: "horizontal_vanes", cluster: "hvacThermostat", attribute: "horizontalVanes", value_min: 0, value_max: 1, value_step: 1, description: "Horizontal vanes: Stopped(0), Swing(1)", manufacturer_code: 18179 }),
        numeric(#{ name: "fan_speed", cluster: "hvacFanCtrl", attribute: "fanSpeed", value_min: 0, value_max: 5, value_step: 1, description: "Fan speed: Auto(0), First(1) - Maximum(5)", manufacturer_code: 18179 }),
        numeric(#{ name: "smart_fan_speed", cluster: "hvacFanCtrl", attribute: "smartFanSpeed", value_min: 0, value_max: 7, value_step: 1, description: "Smart fan speed: Auto (0), Quiet mode (1), First (2) ... Maximum (6), Turbo(7)", manufacturer_code: 18179 }),
        numeric(#{ name: "vanes_swing", cluster: "hvacThermostat", attribute: "vanesSwing", value_min: 0, value_max: 3, value_step: 1, description: "Vanes swing: Stopped(0), Horizontal and vertical swing(1), Horizontal swing(2), Vertical swing(3)", manufacturer_code: 18179 }),
        enum_lookup(#{ name: "status_led", cluster: "hvacThermostat", attribute: "statusLed", lookup: [["normal_mode", 0], ["disabled_if_no_errors", 1], ["disabled_untill_reboot", 2], ["always_disabled", 3], ["green_untill_reboot", 8], ["red_untill_reboot", 9]], description: "Status LED", manufacturer_code: 18179 }),
        binary(#{ name: "quiet_mode", cluster: "hvacFanCtrl", attribute: "quietMode", value_on: ["ON", 1], value_off: ["OFF", 0], description: "Quiet mode", manufacturer_code: 18179 }),
        binary(#{ name: "eco_mode", cluster: "hvacThermostat", attribute: "ecoMode", value_on: ["ON", 1], value_off: ["OFF", 0], description: "Eco mode", manufacturer_code: 18179 }),
        binary(#{ name: "turbo_mode", cluster: "hvacFanCtrl", attribute: "turboMode", value_on: ["ON", 1], value_off: ["OFF", 0], description: "Turbo mode", manufacturer_code: 18179 }),
        binary(#{ name: "ionization", cluster: "hvacThermostat", attribute: "ionization", value_on: ["ON", 1], value_off: ["OFF", 0], description: "Ionization", manufacturer_code: 18179 }),
        binary(#{ name: "screen_light", cluster: "hvacThermostat", attribute: "screenLight", value_on: ["ON", 1], value_off: ["OFF", 0], description: "Screen light", manufacturer_code: 18179 }),
        binary(#{ name: "screen_low_bright", cluster: "hvacThermostat", attribute: "screenLowBright", value_on: ["ON", 1], value_off: ["OFF", 0], description: "Screen low bright", manufacturer_code: 18179 }),
        numeric(#{ name: "target_fan_rpm", cluster: "hvacFanCtrl", attribute: "targetFanRpm", value_min: 0, value_max: 200, value_step: 1, description: "Target fan speed", manufacturer_code: 18179 }),
        numeric(#{ name: "current_fan_rpm", cluster: "hvacFanCtrl", attribute: "currentFanRpm", access: "STATE", value_min: 0, value_max: 200, value_step: 1, description: "Current fan speed", manufacturer_code: 18179 }),
    ],

    configure: [
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("hvacFanCtrl", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        reporting::thermostat_temperature(#{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
    ],
});
