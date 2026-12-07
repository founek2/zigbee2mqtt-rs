// VSmart HS-SW100ZB-VNM — Wall switch 1 gang
// Port of the zigbee-herdsman-converters definition (src/devices/vsmart.ts, "HS-SW100ZB-VNM").
// The commands of the custom cluster vsmartSwitchControl (setLedColor, setVibrationIntensity, setLedBrightnessLevel, setLedIntensity, setTimePeriod, setLedColor, setVibrationIntensity, setLedBrightnessLevel, setLedIntensity, setTimePeriod) are left out: nothing in the definition uses them.

import "local";

device(#{
    zigbee_model: ["HS-SWL100ZB-VNM", "HS-SWN100ZB-VNM", "HS-SWB100ZB-VNM", "HS-SRW100ZB-VNM"],
    model: "HS-SW100ZB-VNM",
    vendor: "VSmart",
    description: "Wall switch 1 gang",

    extend: [
        on_off(#{ power_on_behavior: false }),
        custom_cluster("vsmartSwitchControl", 0, #{  }, #{ manufacturer_code: 4985 }),
        local::led_color_control(),
        local::vibration_intensity_control(),
        local::time_period_control(),
        local::led_intensity_control(),
        local::led_brightness_levels_control(),
    ],
});
