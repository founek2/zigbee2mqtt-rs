// Sinopé SW2500ZB — Zigbee smart light switch
// Port of the zigbee-herdsman-converters definition (src/devices/sinope.ts, "SW2500ZB").

import "local";

device(#{
    // "SW2500ZB-G2": from ZHA (zhaquirks/sinope/light.py, zha-quirks 2.6.0), not in zigbee2mqtt.
    zigbee_model: ["SW2500ZB", "SW2500ZB-G2"],
    model: "SW2500ZB",
    vendor: "Sinopé",
    description: "Zigbee smart light switch",

    exposes: [
        e::action(["up_single", "up_double", "up_hold", "down_single", "down_double", "down_hold"]),
        e::numeric("timer_seconds", access::ALL).with_unit("s").with_description("Automatically turn off load after x seconds").with_value_min(0).with_value_max(65535).with_preset("Disabled", 0, "disabled"),
        e::numeric("led_intensity_on", access::ALL).with_unit("%").with_description("Control status LED intensity when load ON").with_value_min(0).with_value_max(100),
        e::numeric("led_intensity_off", access::ALL).with_unit("%").with_description("Control status LED intensity when load OFF").with_value_min(0).with_value_max(100),
        e::composite("led_color_on", "led_color_on", access::SET).with_description("Control status LED color when load ON").with_feature(e::numeric("r", access::SET)).with_feature(e::numeric("g", access::SET)).with_feature(e::numeric("b", access::SET)),
        e::composite("led_color_off", "led_color_off", access::SET).with_description("Control status LED color when load OFF").with_feature(e::numeric("r", access::SET)).with_feature(e::numeric("g", access::SET)).with_feature(e::numeric("b", access::SET)),
        e::enum_("keypad_lockout", access::ALL, ["unlock", "lock"]).with_description("Enables or disables the device’s buttons"),
        e::numeric("connected_load", access::ALL).with_unit("W").with_description("Load connected in watt").with_value_min(0).with_value_max(1800),
    ],

    from_zigbee: [local::fz_sinope()],
    to_zigbee: [local::tz_timer_seconds(), local::tz_led_intensity_on(), local::tz_led_intensity_off(), local::tz_led_color("led_color_on", "ledColorOn"), local::tz_led_color("led_color_off", "ledColorOff"), local::tz_keypad_lockout(), local::tz_connected_load()],

    extend: [
        custom_cluster("manuSpecificSinope", 65281, #{ "keypadLockout": #{ id: 2, type: 48, write: true, max: 255 }, "firmwareVersion": #{ id: 4, type: 66, write: true }, "outdoorTempToDisplay": #{ id: 16, type: 41, write: true, max: 65535 }, "outdoorTempToDisplayTimeout": #{ id: 17, type: 33, write: true, max: 65535 }, "secondScreenBehavior": #{ id: 18, type: 48, write: true, max: 255 }, "currentTimeToDisplay": #{ id: 32, type: 35, write: true, max: 4294967295 }, "ledIntensityOn": #{ id: 82, type: 32, write: true, max: 255 }, "ledIntensityOff": #{ id: 83, type: 32, write: true, max: 255 }, "ledColorOn": #{ id: 80, type: 34, write: true, max: 16777215 }, "ledColorOff": #{ id: 81, type: 34, write: true, max: 16777215 }, "onLedIntensity": #{ id: 82, type: 32, write: true, max: 255 }, "offLedIntensity": #{ id: 83, type: 32, write: true, max: 255 }, "actionReport": #{ id: 84, type: 48, write: true, max: 255 }, "minimumBrightness": #{ id: 85, type: 33, write: true, max: 65535 }, "connectedLoadRM": #{ id: 96, type: 33, write: true, max: 65535 }, "currentLoad": #{ id: 112, type: 24, write: true }, "ecoMode": #{ id: 113, type: 40, write: true, min: -128, max: 127, "default": -128 }, "ecoMode1": #{ id: 114, type: 32, write: true, max: 255, "default": 255 }, "ecoMode2": #{ id: 115, type: 32, write: true, max: 255, "default": 255 }, "unknown": #{ id: 117, type: 27, write: true, max: 4294967295 }, "drConfigWaterTempMin": #{ id: 118, type: 32, write: true, max: 255 }, "drConfigWaterTempTime": #{ id: 119, type: 32, write: true, max: 255, "default": 2 }, "drWTTimeOn": #{ id: 120, type: 33, write: true, max: 65535 }, "unknown1": #{ id: 128, type: 35, max: 4294967295 }, "dimmerTimmer": #{ id: 160, type: 35, write: true, max: 4294967295 }, "unknown2": #{ id: 256, type: 32, max: 255 }, "floorControlMode": #{ id: 261, type: 48, write: true, max: 255 }, "auxOutputMode": #{ id: 262, type: 48, write: true, max: 255 }, "floorTemperature": #{ id: 263, type: 41, write: true, max: 65535 }, "ambiantMaxHeatSetpointLimit": #{ id: 264, type: 41, write: true, max: 65535 }, "floorMinHeatSetpointLimit": #{ id: 265, type: 41, write: true, max: 65535 }, "floorMaxHeatSetpointLimit": #{ id: 266, type: 41, write: true, max: 65535 }, "temperatureSensor": #{ id: 267, type: 48, write: true, max: 255 }, "floorLimitStatus": #{ id: 268, type: 48, write: true, max: 255 }, "roomTemperature": #{ id: 269, type: 41, write: true, max: 65535 }, "timeFormatToDisplay": #{ id: 276, type: 48, write: true, max: 255 }, "GFCiStatus": #{ id: 277, type: 48, write: true, max: 255 }, "auxConnectedLoad": #{ id: 280, type: 33, write: true, max: 255 }, "connectedLoad": #{ id: 281, type: 33, write: true, max: 65535 }, "pumpProtection": #{ id: 296, type: 32, write: true, max: 255 }, "unknown3": #{ id: 298, type: 48, write: true, max: 255, "default": 60 }, "currentSetpoint": #{ id: 299, type: 41, write: true, max: 65535 }, "reportLocalTemperature": #{ id: 301, type: 41, write: true, min: -32768, max: 32767 }, "flowMeterConfig": #{ id: 576, type: 72, write: true }, "coldLoadPickupStatus": #{ id: 643, type: 32, write: true, max: 255 } }, #{ manufacturer_code: 4508 }),
        on_off(),
        electricity_meter(#{ cluster: "metering", configure_reporting: false, power: false }),
    ],

    configure: [
        zcl::bind("manuSpecificSinope", #{ endpoint: 1 }),
        zcl::report("manuSpecificSinope", "actionReport", 0, 0, 0, #{ endpoint: 1 }),
    ],
});
