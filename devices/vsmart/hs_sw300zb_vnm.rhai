// VSmart HS-SW300ZB-VNM — Wall switch 3 gang
// Port of the zigbee-herdsman-converters definition (src/devices/vsmart.ts, "HS-SW300ZB-VNM").

import "local";

device(#{
    zigbee_model: ["HS-SWL300ZB-VNM"],
    model: "HS-SW300ZB-VNM",
    vendor: "VSmart",
    description: "Wall switch 3 gang",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["1", "2", "3"] }),
        custom_cluster("vsmartSwitchControl", 0, #{  }, #{ manufacturer_code: 4985, commands: #{ "setLedColor": #{ id: 243, parameters: [#{ "name": "data", "type": 1001 }] }, "setVibrationIntensity": #{ id: 240, parameters: [#{ "name": "data", "type": 1001 }] }, "setLedBrightnessLevel": #{ id: 244, parameters: [#{ "name": "data", "type": 1001 }] }, "setLedIntensity": #{ id: 242, parameters: [#{ "name": "data", "type": 1001 }] }, "setTimePeriod": #{ id: 245, parameters: [#{ "name": "data", "type": 1001 }] } }, commands_response: #{ "setLedColor": #{ id: 243, parameters: [#{ "name": "data", "type": 1001 }] }, "setVibrationIntensity": #{ id: 240, parameters: [#{ "name": "data", "type": 1001 }] }, "setLedBrightnessLevel": #{ id: 244, parameters: [#{ "name": "data", "type": 1001 }] }, "setLedIntensity": #{ id: 242, parameters: [#{ "name": "data", "type": 1001 }] }, "setTimePeriod": #{ id: 245, parameters: [#{ "name": "data", "type": 1001 }] } } }),
        local::led_color_control(),
        local::vibration_intensity_control(),
        local::time_period_control(),
        local::led_intensity_control(),
        local::led_brightness_levels_control(),
    ],
});
