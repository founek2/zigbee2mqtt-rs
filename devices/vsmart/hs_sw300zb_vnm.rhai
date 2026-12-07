// VSmart HS-SW300ZB-VNM — Wall switch 3 gang
// Port of the zigbee-herdsman-converters definition (src/devices/vsmart.ts, "HS-SW300ZB-VNM").
// The commands of the custom cluster vsmartSwitchControl (setLedColor, setVibrationIntensity, setLedBrightnessLevel, setLedIntensity, setTimePeriod, setLedColor, setVibrationIntensity, setLedBrightnessLevel, setLedIntensity, setTimePeriod) are left out: nothing in the definition uses them.

import "local";

device(#{
    zigbee_model: ["HS-SWL300ZB-VNM"],
    model: "HS-SW300ZB-VNM",
    vendor: "VSmart",
    description: "Wall switch 3 gang",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["1", "2", "3"] }),
        custom_cluster("vsmartSwitchControl", 0, #{  }, #{ manufacturer_code: 4985 }),
        local::led_color_control(),
        local::vibration_intensity_control(),
        local::time_period_control(),
        local::led_intensity_control(),
        local::led_brightness_levels_control(),
    ],
});
