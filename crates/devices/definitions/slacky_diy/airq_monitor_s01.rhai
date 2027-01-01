// Slacky-DIY AirQ_Monitor_S01 — Air quality monitor
// Port of the zigbee-herdsman-converters definition (src/devices/slacky_diy.ts, "AirQ_Monitor_S01").

import "local";

device(#{
    zigbee_model: ["AirQ_Monitor_S01"],
    model: "AirQ_Monitor_S01",
    vendor: "Slacky-DIY",
    description: "Air quality monitor",
    version: "0.0.1",
    ota: true,

    extend: [
        numeric(#{ name: "co2", cluster: "msCO2", label: "CO2", attribute: "measuredValue", reporting: #{ min: 10, max: 3600, change: 1e-05 }, description: "Measured value", unit: "ppm", scale: 1e-06, access: "STATE_GET" }),
        numeric(#{ name: "voc_index", access: "STATE_GET", cluster: "genAnalogInput", attribute: "presentValue", reporting: #{ min: 10, max: 3600, change: 30 }, unit: "VOC Index points", description: "VOC index" }),
        temperature(),
        humidity(),
        pressure(),
        illuminance(),
        enum_lookup(#{ name: "display_rotate", lookup: [["horizontal", 0], ["vertical", 1]], cluster: "hvacUserInterfaceCfg", attribute: #{ id: 61450, type: 48 }, reporting: #{ min: 0, max: 65000, change: 0 }, description: "Display orientation (horizontal/vertical)" }),
        enum_lookup(#{ name: "display_inversion", lookup: [["black_on_white", 0], ["white_on_black", 1]], cluster: "hvacUserInterfaceCfg", attribute: #{ id: 61451, type: 48 }, reporting: #{ min: 0, max: 65000, change: 0 }, description: "Display inversion (black on white/white on black)" }),
        enum_lookup(#{ name: "temperature_display_mode", lookup: [["celsius", 0], ["fahrenheit", 1]], cluster: "hvacUserInterfaceCfg", attribute: "tempDisplayMode", reporting: #{ min: 0, max: 65000, change: 0 }, description: "The units of the temperature displayed on the device screen" }),
        numeric(#{ name: "temperature_offset", cluster: "msTemperatureMeasurement", attribute: #{ id: 61440, type: 41 }, unit: "°C", value_min: -5, value_max: 5, value_step: 0.1, scale: 100, description: "Offset to add/subtract to the inside temperature" }),
        numeric(#{ name: "read_interval", cluster: "msTemperatureMeasurement", attribute: #{ id: 61441, type: 33 }, unit: "Sec", value_min: 5, value_max: 600, value_step: 1, description: "Sensors reading period" }),
        binary(#{ name: "enabling_co2_control", cluster: "msCO2", attribute: #{ id: 61442, type: 16 }, description: "Enables/disables CO2 control", value_on: ["ON", 1], value_off: ["OFF", 0] }),
        numeric(#{ name: "low_co2", cluster: "msCO2", attribute: #{ id: 61443, type: 33 }, unit: "ppm", value_min: 400, value_max: 2000, value_step: 1, description: "CO2 low turn-off limit" }),
        numeric(#{ name: "high_co2", cluster: "msCO2", attribute: #{ id: 61444, type: 33 }, unit: "ppm", value_min: 400, value_max: 2000, value_step: 1, description: "CO2 high turn-on limit" }),
        binary(#{ name: "enabling_voc_control", cluster: "genAnalogInput", attribute: #{ id: 61445, type: 16 }, description: "Enables/disables VOC control", value_on: ["ON", 1], value_off: ["OFF", 0] }),
        numeric(#{ name: "low_voc", cluster: "genAnalogInput", attribute: #{ id: 61446, type: 33 }, unit: "VOC index points", value_min: 1, value_max: 500, value_step: 1, description: "VOC low turn-off limit" }),
        numeric(#{ name: "high_voc", cluster: "genAnalogInput", attribute: #{ id: 61447, type: 33 }, unit: "VOC index points", value_min: 1, value_max: 500, value_step: 1, description: "VOC high turn-on limit" }),
        enum_lookup(#{ name: "switch_actions", lookup: [["off", 0], ["on", 1]], cluster: "genOnOffSwitchCfg", attribute: "switchActions", description: "Actions switch" }),
        local::led_brightness(),
        binary(#{ name: "enabling_sound", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 61452, type: 16 }, description: "Enables/disables sound", value_on: ["ON", 1], value_off: ["OFF", 0] }),
        numeric(#{ name: "frc_co2_correction", access: "STATE_GET", cluster: "msCO2", attribute: #{ id: 61448, type: 41 }, reporting: #{ min: 0, max: 3600, change: 0 }, unit: "ppm", description: "FRC CO2 correction" }),
        local::features_sensors(),
        numeric(#{ name: "life_time", access: "STATE_GET", cluster: "genTime", attribute: "time", reporting: #{ min: 60, max: 3600, change: 0 }, unit: "h", description: "Life time of device" }),
    ],

    configure: [
        zcl::read("genLevelCtrl", ["currentLevel"], #{ endpoint: 1 }),
    ],
});
